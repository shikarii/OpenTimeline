//! Kafka/Redpanda event consumer.

use rdkafka::config::ClientConfig;
use rdkafka::consumer::{CommitMode, Consumer, StreamConsumer};
use rdkafka::Message;
use tokio_stream::StreamExt;

/// Event consumer error.
#[derive(Debug, thiserror::Error)]
pub enum ConsumerError {
    /// Kafka consumer error.
    #[error("kafka consume: {0}")]
    Kafka(#[from] rdkafka::error::KafkaError),
}

/// Consumes protobuf-encoded events from Redpanda topics.
pub struct EventConsumer {
    consumer: StreamConsumer,
}

impl EventConsumer {
    /// Create a new event consumer subscribed to the given topics.
    pub fn new(brokers: &str, group_id: &str, topics: &[&str]) -> Result<Self, ConsumerError> {
        let consumer: StreamConsumer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("group.id", group_id)
            .set("enable.auto.commit", "false")
            .set("auto.offset.reset", "earliest")
            .create()?;

        consumer.subscribe(topics)?;
        Ok(Self { consumer })
    }

    /// Process messages in a loop, calling `handler` for each payload.
    ///
    /// The handler receives the raw bytes of the protobuf-encoded message.
    pub async fn run<F>(&self, mut handler: F) -> Result<(), ConsumerError>
    where
        F: FnMut(&[u8]) -> Result<(), ConsumerError>,
    {
        let mut stream = self.consumer.stream();
        while let Some(result) = stream.next().await {
            let msg = result?;
            if let Some(payload) = msg.payload() {
                handler(payload)?;
            }
            self.consumer.commit_message(&msg, CommitMode::Async)?;
        }
        Ok(())
    }
}
