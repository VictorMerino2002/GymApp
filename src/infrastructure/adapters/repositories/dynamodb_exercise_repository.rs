use std::sync::Arc;

use async_trait::async_trait;
use aws_sdk_dynamodb::{Client, types::AttributeValue};

use crate::{
    application::ports::repositories::ExerciseRepository,
    domain::{entities::Exercise, value_objects::Error},
    infrastructure::adapters::repositories::dynamodb_batch::batch_get_by_ids,
};

pub struct DynamodbExerciseRepository {
    client: Client,
    table_name: String,
}

impl DynamodbExerciseRepository {
    pub fn new(client: Client, table_name: impl Into<String>) -> Self {
        Self {
            client,
            table_name: table_name.into(),
        }
    }
}

#[async_trait]
impl ExerciseRepository for DynamodbExerciseRepository {
    async fn find_by_id(&self, id: &str) -> Result<Option<Exercise>, Error> {
        let output = self
            .client
            .get_item()
            .table_name(&self.table_name)
            .key("id", AttributeValue::S(id.to_string()))
            .send()
            .await
            .map_err(|_| Error::internal_server("Could not get exercise"))?;

        output
            .item
            .map(|item| {
                serde_dynamo::from_item(item)
                    .map_err(|_| Error::internal_server("Could not get exercise"))
            })
            .transpose()
    }

    async fn find_by_ids(&self, ids: &[String]) -> Result<Vec<Exercise>, Error> {
        let items = batch_get_by_ids(
            &self.client,
            &self.table_name,
            ids,
            "Could not get exercises",
        )
        .await?;

        serde_dynamo::from_items(items)
            .map_err(|_| Error::internal_server("Could not get exercises"))
    }

    async fn find_all(&self) -> Result<Arc<Vec<Exercise>>, Error> {
        let items = self
            .client
            .scan()
            .table_name(&self.table_name)
            .into_paginator()
            .items()
            .send()
            .collect::<Result<Vec<_>, _>>()
            .await
            .map_err(|_| Error::internal_server("Could not get exercises"))?;

        serde_dynamo::from_items(items)
            .map(Arc::new)
            .map_err(|_| Error::internal_server("Could not get exercises"))
    }

    async fn save(&self, exercise: &Exercise) -> Result<(), Error> {
        let item = serde_dynamo::to_item(exercise)
            .map_err(|_| Error::internal_server("Could not save exercise"))?;

        self.client
            .put_item()
            .table_name(&self.table_name)
            .set_item(Some(item))
            .send()
            .await
            .map_err(|_| Error::internal_server("Could not save exercise"))?;

        Ok(())
    }

    async fn delete(&self, id: &str) -> Result<(), Error> {
        self.client
            .delete_item()
            .table_name(&self.table_name)
            .key("id", AttributeValue::S(id.to_string()))
            .send()
            .await
            .map_err(|_| Error::internal_server("Could not delete exercise"))?;

        Ok(())
    }
}
