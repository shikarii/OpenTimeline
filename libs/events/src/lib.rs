//! Kafka/Redpanda event producer and consumer.

pub mod consumer;
pub mod producer;

pub use consumer::EventConsumer;
pub use producer::EventProducer;
