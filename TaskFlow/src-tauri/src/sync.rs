use serde::{Deserialize, Serialize};
use yrs::updates::decoder::Decode;
use yrs::{Doc, Map, MapRef, ReadTxn, StateVector, Transact, TransactionMut, Update};

use crate::models::{Task, TaskWeight, TeamMember};

const TASKS_MAP_NAME: &str = "tasks";
const MEMBERS_MAP_NAME: &str = "members";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Command {
    Add {
        task: Task,
    },
    Toggle {
        id: String,
        updated_at: String,
    },
    Delete {
        id: String,
    },
    UpdateDetails {
        id: String,
        title: String,
        description: String,
        #[serde(default)]
        weight: Option<TaskWeight>,
        #[serde(default)]
        due_date: Option<String>,
        #[serde(default)]
        assignee_id: Option<String>,
        #[serde(default)]
        assignee_name: Option<String>,
        updated_at: String,
    },
    UpsertMember {
        member: TeamMember,
    },
}

fn tasks_map(doc: &Doc) -> MapRef {
    doc.get_or_insert_map(TASKS_MAP_NAME)
}

fn members_map(doc: &Doc) -> MapRef {
    doc.get_or_insert_map(MEMBERS_MAP_NAME)
}

fn read_tasks<T: ReadTxn>(tasks_map: &MapRef, txn: &T) -> Vec<Task> {
    tasks_map
        .iter(txn)
        .map(|(_, raw_value)| raw_value.to_string(txn))
        .filter_map(|json_str| serde_json::from_str::<Task>(&json_str).ok())
        .collect()
}

fn update_task(
    tasks_map: &MapRef,
    write_txn: &mut TransactionMut,
    id: &str,
    mutate: impl FnOnce(&mut Task),
) -> bool {
    let Some(raw_value) = tasks_map.get(write_txn, id) else {
        return false;
    };
    let Ok(mut task) = serde_json::from_str::<Task>(&raw_value.to_string(write_txn)) else {
        return false;
    };
    mutate(&mut task);
    let serialized = serde_json::to_string(&task).expect("serialize task");
    tasks_map.insert(write_txn, id, serialized);
    true
}

pub fn apply_command(doc: &Doc, command: Command) -> bool {
    let tasks_map = tasks_map(doc);
    let members_map = members_map(doc);
    let mut write_txn = doc.transact_mut();

    match command {
        Command::Add { task } => {
            let serialized = serde_json::to_string(&task).expect("serialize task");
            tasks_map.insert(&mut write_txn, task.id, serialized);
            true
        }
        Command::Delete { id } => tasks_map.remove(&mut write_txn, id.as_str()).is_some(),
        Command::Toggle { id, updated_at } => {
            update_task(&tasks_map, &mut write_txn, &id, |task| {
                task.completed = !task.completed;
                task.updated_at = Some(updated_at);
            })
        }
        Command::UpdateDetails {
            id,
            title,
            description,
            weight,
            due_date,
            assignee_id,
            assignee_name,
            updated_at,
        } => update_task(&tasks_map, &mut write_txn, &id, |task| {
            task.title = title;
            task.description = description;
            if let Some(weight) = weight {
                task.weight = weight;
            }
            task.due_date = Task::normalize_due_date(due_date);
            task.assignee_id = assignee_id;
            task.assignee_name = assignee_name;
            task.updated_at = Some(updated_at);
        }),
        Command::UpsertMember { member } => {
            let serialized = serde_json::to_string(&member).expect("serialize member");
            members_map.insert(&mut write_txn, member.id, serialized);
            true
        }
    }
}

pub fn encode_update(doc: &Doc) -> Vec<u8> {
    doc.transact()
        .encode_state_as_update_v1(&StateVector::default())
}

pub fn merge_update(
    local_doc: &Doc,
    remote_update_bytes: &[u8],
) -> Result<(), yrs::encoding::read::Error> {
    let update = Update::decode_v1(remote_update_bytes)?;
    local_doc.transact_mut().apply_update(update);
    Ok(())
}

pub fn list_tasks(doc: &Doc) -> Vec<Task> {
    let tasks_map = tasks_map(doc);
    let read_txn = doc.transact();
    let mut tasks = read_tasks(&tasks_map, &read_txn);
    tasks.sort_by(|a, b| {
        a.created_at
            .cmp(&b.created_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    tasks
}

pub fn list_members(doc: &Doc) -> Vec<TeamMember> {
    let map = members_map(doc);
    let read_txn = doc.transact();
    let mut members: Vec<TeamMember> = map
        .iter(&read_txn)
        .map(|(_, raw)| raw.to_string(&read_txn))
        .filter_map(|json_str| serde_json::from_str::<TeamMember>(&json_str).ok())
        .collect();
    members.sort_by(|a, b| {
        a.joined_at
            .cmp(&b.joined_at)
            .then_with(|| a.id.cmp(&b.id))
    });
    members
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_update_toggle_and_delete() {
        let doc = Doc::new();
        let member = TeamMember {
            id: "dev-1".into(),
            name: "Minh".into(),
            joined_at: "100".into(),
        };
        assert!(apply_command(&doc, Command::UpsertMember { member }));

        let task = Task::new(
            "1",
            "team-1",
            "Viết backend",
            "Mô tả ban đầu",
            "2026-12-12T00:00:00Z",
            crate::models::TaskWeight::Medium,
            None,
            None,
            None,
        );
        assert!(apply_command(&doc, Command::Add { task }));

        let updated = apply_command(
            &doc,
            Command::UpdateDetails {
                id: "1".into(),
                title: "Viết backend xong".into(),
                description: "Đã cập nhật".into(),
                weight: Some(TaskWeight::High),
                due_date: Some("2026-12-20".into()),
                assignee_id: Some("dev-1".into()),
                assignee_name: Some("Minh".into()),
                updated_at: "2026-12-12T01:00:00Z".into(),
            },
        );
        assert!(updated);

        assert!(apply_command(
            &doc,
            Command::Toggle {
                id: "1".into(),
                updated_at: "2026-12-12T02:00:00Z".into(),
            },
        ));

        let tasks = list_tasks(&doc);
        assert_eq!(tasks.len(), 1);
        assert_eq!(tasks[0].title, "Viết backend xong");
        assert_eq!(tasks[0].description, "Đã cập nhật");
        assert_eq!(tasks[0].weight, TaskWeight::High);
        assert_eq!(tasks[0].due_date.as_deref(), Some("2026-12-20"));
        assert_eq!(tasks[0].assignee_id.as_deref(), Some("dev-1"));
        assert_eq!(tasks[0].assignee_name.as_deref(), Some("Minh"));
        assert_eq!(list_members(&doc).len(), 1);
        assert!(tasks[0].completed);
        assert_eq!(tasks[0].updated_at.as_deref(), Some("2026-12-12T02:00:00Z"));

        assert!(apply_command(&doc, Command::Delete { id: "1".into() }));
        assert!(list_tasks(&doc).is_empty());
    }
}
