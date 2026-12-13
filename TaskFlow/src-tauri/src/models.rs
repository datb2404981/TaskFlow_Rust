use serde::{Deserialize, Serialize};

#[derive(Debug,Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all="lowercase")]
pub enum TaskWeight {
    Low, Medium, High
}

impl From<&str> for TaskWeight {
    fn from(value: &str) ->  Self {
        match value.trim().to_ascii_lowercase().as_str(){
            "low" => Self::Low,
            "high" => Self::High,
            _ => Self::Medium,
        }
    }
}

impl From<String> for TaskWeight{
    fn from(value: String) -> Self{
        Self::from(value.as_str())
    }
}

impl Default for TaskWeight {
    fn default() -> Self {
        Self::Medium
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceProfile {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamMember {
    pub id: String,
    pub name: String,
    pub joined_at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TeamFolder {
    pub id: String,
    pub name: String,
    pub is_personal: bool,
    pub created_at: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Task {
    pub id: String,
    #[serde(default = "default_folder_id")]
    pub folder_id: String,
    pub title: String,
    pub description: String,
    pub completed: bool,
    #[serde(default)]
    pub weight: TaskWeight,
    #[serde(default)]
    pub due_date: Option<String>,
    #[serde(default)]
    pub assignee_id: Option<String>,
    #[serde(default)]
    pub assignee_name: Option<String>,
    pub created_at: String,
    pub updated_at: Option<String>,
}

fn default_folder_id() -> String {
    "personal".to_string()
}

impl Task {
    pub fn normalize_due_date(due_date: Option<String>) -> Option<String> {
        due_date.and_then(|value| {
            let trimmed = value.trim().to_string();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed)
            }
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: impl Into<String>,
        folder_id: impl Into<String>,
        title: impl Into<String>,
        description: impl Into<String>,
        created_at: impl Into<String>,
        weight: impl Into<TaskWeight>,
        due_date: Option<String>,
        assignee_id: Option<String>,
        assignee_name: Option<String>,
    ) -> Self {
        Self {
            id: id.into(),
            folder_id: folder_id.into(),
            title: title.into(),
            description: description.into(),
            completed: false,
            weight: weight.into(),
            due_date: Self::normalize_due_date(due_date),
            assignee_id,
            assignee_name,
            created_at: created_at.into(),
            updated_at: None,
        }
    }
}
