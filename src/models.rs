use chrono::{DateTime, Utc};
use serde::{de::Deserializer, Deserialize, Serialize};

fn null_to_default<'de, D, T>(deserializer: D) -> Result<T, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de> + Default,
{
    Ok(Option::<T>::deserialize(deserializer)?.unwrap_or_default())
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct User {
    pub id: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub name: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub username: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Project {
    pub id: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub title: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub description: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub identifier: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub is_archived: bool,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Label {
    pub id: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub title: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub hex_color: String,
}

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct Task {
    pub id: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub title: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub description: String,
    #[serde(default, deserialize_with = "null_to_default")]
    pub done: bool,
    #[serde(default, deserialize_with = "null_to_default")]
    pub priority: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub percent_done: f64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub project_id: i64,
    #[serde(default, deserialize_with = "null_to_default")]
    pub labels: Vec<Label>,
    #[serde(default, deserialize_with = "null_to_default")]
    pub assignees: Vec<User>,
    pub due_date: Option<DateTime<Utc>>,
    pub updated: Option<DateTime<Utc>>,
    pub created: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct CreateTaskRequest {
    pub title: String,
    pub description: String,
    pub priority: i64,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct UpdateTaskRequest {
    pub title: String,
    pub description: String,
    pub done: bool,
    pub priority: i64,
    pub percent_done: f64,
    pub project_id: i64,
}
