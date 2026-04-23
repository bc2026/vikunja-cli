use anyhow::{Context, Result};
use reqwest::Client;

use crate::{
    config::Config,
    models::{CreateTaskRequest, Project, Task, UpdateTaskRequest},
};

#[derive(Clone)]
pub struct VikunjaClient {
    client: Client,
    base_url: String,
}

impl VikunjaClient {
    pub fn new(config: &Config) -> Result<Self> {
        let client = Client::builder()
            .user_agent("vikunja-cli/0.1.0")
            .default_headers({
                let mut headers = reqwest::header::HeaderMap::new();
                let value = format!("Bearer {}", config.token);
                headers.insert(
                    reqwest::header::AUTHORIZATION,
                    value.parse().context("invalid Vikunja token header")?,
                );
                headers
            })
            .build()
            .context("failed to build http client")?;

        Ok(Self {
            client,
            base_url: format!("{}/api/v1", config.base_url),
        })
    }

    pub async fn projects(&self) -> Result<Vec<Project>> {
        self.client
            .get(format!("{}/projects", self.base_url))
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<Project>>()
            .await
            .context("failed to decode projects response")
    }

    pub async fn tasks(&self, project: Option<i64>) -> Result<Vec<Task>> {
        let mut request = self.client.get(format!("{}/tasks", self.base_url)).query(&[
            ("sort_by", "updated"),
            ("order_by", "desc"),
        ]);

        if let Some(project_id) = project {
            request = request.query(&[("filter", format!("project_id = {}", project_id))]);
        }

        request
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<Task>>()
            .await
            .context("failed to decode tasks response")
    }

    pub async fn task(&self, task_id: i64) -> Result<Task> {
        self.client
            .get(format!("{}/tasks/{}", self.base_url, task_id))
            .send()
            .await?
            .error_for_status()?
            .json::<Task>()
            .await
            .context("failed to decode task response")
    }

    pub async fn create_task(&self, project_id: i64, request: &CreateTaskRequest) -> Result<Task> {
        self.client
            .put(format!("{}/projects/{}/tasks", self.base_url, project_id))
            .json(request)
            .send()
            .await?
            .error_for_status()?
            .json::<Task>()
            .await
            .context("failed to decode create task response")
    }

    pub async fn update_task(&self, task_id: i64, request: &UpdateTaskRequest) -> Result<Task> {
        self.client
            .post(format!("{}/tasks/{}", self.base_url, task_id))
            .json(request)
            .send()
            .await?
            .error_for_status()?
            .json::<Task>()
            .await
            .context("failed to decode update task response")
    }
}
