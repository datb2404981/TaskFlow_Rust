use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel,Serialize, Deserialize)]
#[sea_orm(table_name="tasks")]
#[serde(rename_all="camelCase")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment =false)]
    pub id: String,
    pub title: String,
    pub description: String,
    pub completed: bool,
    pub weight: String,
    pub due_date: Option<String>,
    pub created_at: String,
    pub updated_at: Option<String>
}

#[derive(Copy,Clone,Debug,EnumIter, DeriveRelation)]
pub enum Relation{}

impl ActiveModelBehavior for ActiveModel{}
