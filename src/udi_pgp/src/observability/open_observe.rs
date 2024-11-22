use base64::Engine;
use opentelemetry::{global, Key, KeyValue};
use opentelemetry_otlp::WithExportConfig;
use opentelemetry_sdk::{
    metrics::{
        reader::{DefaultAggregationSelector, DefaultTemporalitySelector},
        Aggregation, Instrument, MeterProviderBuilder, PeriodicReader, SdkMeterProvider, Stream,
    },
    runtime,
    trace::{BatchConfig, RandomIdGenerator, Sampler, Tracer},
    Resource,
};
use opentelemetry_semantic_conventions::{
    resource::{DEPLOYMENT_ENVIRONMENT, SERVICE_NAME, SERVICE_VERSION},
    SCHEMA_URL,
};
use tonic::metadata::MetadataMap;

use crate::config::OpenObserveConfig;

// Create the required Metadata headers for OpenObserve
fn otl_metadata(config: &OpenObserveConfig) -> MetadataMap {
    let auth = format!("{}:{}", config.email, config.password);
    let organization = config.organization.clone().unwrap_or("default".to_string());
    let stream_name = config.stream_name.clone().unwrap_or("default".to_string());

    let mut map = MetadataMap::with_capacity(3);
    let authorization_value = base64::engine::general_purpose::STANDARD_NO_PAD.encode(auth);
    map.insert(
        "authorization",
        format!("Basic {authorization_value}").parse().unwrap(),
    );
    map.insert("organization", organization.parse().unwrap());
    map.insert("stream-name", stream_name.parse().unwrap());

    map
}

fn resource() -> Resource {
    Resource::from_schema_url(
        [
            KeyValue::new(SERVICE_NAME, env!("CARGO_PKG_NAME")),
            KeyValue::new(SERVICE_VERSION, env!("CARGO_PKG_VERSION")),
            KeyValue::new(DEPLOYMENT_ENVIRONMENT, "prod"),
        ],
        SCHEMA_URL,
    )
}

pub fn init_meter_provider(config: &OpenObserveConfig) -> SdkMeterProvider {
    let endpoint = config
        .clone()
        .grpc_endpoint
        .unwrap_or("http://localhost:5081".to_string());

    let exporter = opentelemetry_otlp::new_exporter()
        .tonic()
        // .http()
        // NOTE: The default endpoint of OpenObserve is on port 5081
        // whereas OTL default is http://localhost:4317
        .with_endpoint(endpoint)
        .with_metadata(otl_metadata(config))
        // .with_headers(otl_metadata())
        .build_metrics_exporter(
            Box::new(DefaultAggregationSelector::new()),
            Box::new(DefaultTemporalitySelector::new()),
        )
        .unwrap();

    let reader = PeriodicReader::builder(exporter, runtime::Tokio)
        .with_interval(std::time::Duration::from_secs(
            config.scrape_duration.unwrap_or(5),
        ))
        .build();

    // For debugging in development
    let stdout_reader = PeriodicReader::builder(
        opentelemetry_stdout::MetricsExporter::default(),
        runtime::Tokio,
    )
    .build();

    // Rename foo metrics to foo_named and drop key_2 attribute
    let view_foo = |instrument: &Instrument| -> Option<Stream> {
        if instrument.name == "foo" {
            Some(
                Stream::new()
                    .name("foo_named")
                    .allowed_attribute_keys([Key::from("key_1")]),
            )
        } else {
            None
        }
    };

    // Set Custom histogram boundaries for baz metrics
    let view_baz = |instrument: &Instrument| -> Option<Stream> {
        if instrument.name == "baz" {
            Some(
                Stream::new()
                    .name("baz")
                    .aggregation(Aggregation::ExplicitBucketHistogram {
                        boundaries: vec![0.0, 2.0, 4.0, 8.0, 16.0, 32.0, 64.0],
                        record_min_max: true,
                    }),
            )
        } else {
            None
        }
    };

    let meter_provider = MeterProviderBuilder::default()
        .with_resource(resource())
        .with_reader(reader)
        .with_reader(stdout_reader)
        .with_view(view_foo)
        .with_view(view_baz)
        .build();

    global::set_meter_provider(meter_provider.clone());

    meter_provider
}

// Construct Tracer for OpenTelemetryLayer
pub fn init_tracer(config: &OpenObserveConfig) -> Tracer {
    let endpoint = config
        .grpc_endpoint
        .clone()
        .unwrap_or("http://localhost:5081".to_string());

    opentelemetry_otlp::

    opentelemetry_otlp::new_pipeline()
        .tracing()
        .with_trace_config(
            opentelemetry_sdk::trace::Config::default()
                // Customize sampling strategy
                .with_sampler(Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
                    1.0,
                ))))
                // If export trace to AWS X-Ray, you can use XrayIdGenerator
                .with_id_generator(RandomIdGenerator::default())
                .with_resource(resource()),
        )
        .with_batch_config(BatchConfig::default())
        .with_exporter(
            opentelemetry_otlp::new_exporter()
                .tonic()
                // .http()
                // NOTE: The default endpoint of OpenObserve is on port 5081
                // whereas OTL default is http://localhost:4317
                .with_endpoint(endpoint)
                .with_metadata(otl_metadata(config)), // .with_headers(otl_metadata()),
        )
        .install_batch(runtime::Tokio)
        .unwrap()
}
