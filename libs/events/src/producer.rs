//! Kafka/Redpanda event producer.

use prost::Message;
use rdkafka::config::ClientConfig;
use rdkafka::producer::{FutureProducer, FutureRecord};
use std::time::Duration;

/// Event producer error.
#[derive(Debug, thiserror::Error)]
pub enum ProducerError {
    /// Kafka producer error.
    #[error("kafka produce: {0}")]
    Kafka(String),
}

/// Publishes protobuf-encoded events to Redpanda topics.
#[derive(Clone)]
pub struct EventProducer {
    producer: FutureProducer,
    topic: String,
}

impl EventProducer {
    /// Create a new event producer.
    pub fn new(brokers: &str, topic: &str) -> Result<Self, ProducerError> {
        let producer: FutureProducer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("message.timeout.ms", "5000")
            .create()
            .map_err(|e| ProducerError::Kafka(e.to_string()))?;

        Ok(Self {
            producer,
            topic: topic.to_string(),
        })
    }

    /// Publish a protobuf message, keyed by `partition_key` (typically actor_id).
    pub async fn publish<M: Message>(
        &self,
        partition_key: &str,
        message: &M,
    ) -> Result<(), ProducerError> {
        let payload = message.encode_to_vec();
        let record = FutureRecord::to(&self.topic)
            .key(partition_key)
            .payload(&payload);

        self.producer
            .send(record, Duration::from_secs(5))
            .await
            .map_err(|(e, _)| ProducerError::Kafka(e.to_string()))?;

        Ok(())
    }
}
