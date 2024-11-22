use std::time::Duration;

use opentelemetry::metrics::MeterProvider;
use opentelemetry::KeyValue;
use opentelemetry_otlp::{ExportConfig, Protocol, WithExportConfig};
use opentelemetry_sdk::{
    trace::{self, RandomIdGenerator, Sampler, TracerProvider},
    Resource,
};
use tracing::instrument::{WithDispatch, WithSubscriber};


pub fn init_tracing(port: u16) -> anyhow::Result<WithDispatch<TracerProvider>> {
    let exporter = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_endpoint(format!("http://localhost:{port}"))
        .with_timeout(Duration::from_secs(3))
        .build()?;

    let tracer_config = trace::Config::default()
        .with_sampler(Sampler::AlwaysOn)
        .with_id_generator(RandomIdGenerator::default())
        .with_max_events_per_span(64)
        .with_max_attributes_per_span(16)
        .with_resource(Resource::new(vec![KeyValue::new(
            "service.name",
            "surveilr",
        )]));

    let tracer = opentelemetry_sdk::trace::TracerProvider::builder()
        .with_config(tracer_config)
        .with_simple_exporter(exporter)
        .build()
        .with_current_subscriber();

    Ok(tracer)
}

pub fn init_metrics(port: u16) -> anyhow::Result<()> {
    let export_config = ExportConfig {
        endpoint: Some(format!("http://localhost:{port}").to_string()),
        timeout: Duration::from_secs(3),
        protocol: Protocol::HttpBinary,
    };

    let _metrics_exporter = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_export_config(export_config)
        .build()?;

    let metrics_provider = opentelemetry_sdk::metrics::SdkMeterProvider::builder()
        .with_resource(Resource::new(vec![KeyValue::new(
            "service.name",
            "surveilr",
        )]))
        .build();

    metrics_provider.meter("surveilr");
    let _meter = metrics_provider.with_current_subscriber();

    let _log_exporter = opentelemetry_sdk::logs::LoggerProvider::builder()
        .build()
        .with_current_subscriber();

    Ok(())
}
