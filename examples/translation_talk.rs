use anyhow::Result;
use cpal::traits::DeviceTrait;
use std::sync::Arc;
use tokio::signal;

use transono::audio::{AudioDevicesCpal, AudioInputCpal, AudioOutputCpal, LatencyStats};
use transono::line::TranslationLine;
use transono::providers::openai::translation::{
    OpenAITranslationConfig, OpenAITranslationProvider,
};

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();

    rustls::crypto::ring::default_provider()
        .install_default()
        .expect("failed to install rustls provider");

    let devices = AudioDevicesCpal::new();

    let capture = devices.default_input()?;
    let playback = devices.default_output()?;

    println!("Translator Example");
    println!("===========================");
    println!();

    println!("Input device : {}", capture.description()?);
    println!(
        "Input format: {:?}",
        capture.default_input_config()?.sample_format()
    );
    println!("Output device: {}", playback.description()?);
    println!(
        "Output format: {:?}",
        playback.default_output_config()?.sample_format()
    );

    let config = OpenAITranslationConfig::from_env()?.with_lang("en").clone();

    let remote_formats = config.audio_formats();

    let remote_input_spec = remote_formats.input.spec();
    let remote_output_spec = remote_formats.output.spec();

    println!(
        "OpenAI input: {} Hz, {} channel(s), output: {} Hz, {} channel(s)",
        remote_input_spec.rate(),
        remote_input_spec.channels().count(),
        remote_output_spec.rate(),
        remote_output_spec.channels().count(),
    );

    println!();
    println!("Connecting...");

    let provider = OpenAITranslationProvider::new(config);

    let input_sample_rate = capture.default_input_config()?.sample_rate();
    let output_sample_rate = playback.default_output_config()?.sample_rate();

    println!("Capture: {} Hz", input_sample_rate);
    println!("Remote input : {} Hz", remote_input_spec.rate());
    println!("Remote output: {} Hz", remote_output_spec.rate());
    println!("Playback: {} Hz", output_sample_rate);

    let stats = Arc::new(LatencyStats::default());

    let input = AudioInputCpal::new(capture, stats.clone())?;
    let output = AudioOutputCpal::new(playback, stats.clone())?;

    // TranslationLine
    let mut line = TranslationLine::new(provider, Box::new(input), Box::new(output), stats).await?;

    // TranslationLine automatically configures converters and resamplers
    // based on hardware and provider formats.
    println!("Auto-configuring pipelines...");

    println!("Run...");

    line.run().await?;

    println!("Connected.");
    println!("Press Ctrl+C to stop.");

    signal::ctrl_c().await?;

    println!("Stopping...");

    line.stop().await?;

    let latency = line.latency();
    print_latency_stats(latency);

    println!("Done.");

    Ok(())
}

fn print_latency_stats(snapshot: transono::audio::LatencySnapshot) {
    println!();
    println!("Latency Statistics (ms):");
    println!("---------------------------------------------------------------");
    println!("Stage             | Min    | Avg    | Max    | Last   |");
    println!("---------------------------------------------------------------");
    print_metric("Input Pipeline ", snapshot.input_pipeline);
    print_metric("Input Total    ", snapshot.input_total);
    print_metric("Output Pipeline", snapshot.output_pipeline);
    print_metric("Output Total   ", snapshot.output_total);
    println!("---------------------------------------------------------------");
    println!(
        "Dropped: Input: {}, Network: {}, Output: {}",
        snapshot.dropped_input, snapshot.dropped_network, snapshot.dropped_output
    );
    println!("---------------------------------------------------------------");
}

fn print_metric(name: &str, m: transono::audio::MetricSnapshot) {
    println!(
        "{} | {:6.2} | {:6.2} | {:6.2} | {:6.2} |",
        name, m.min_ms, m.avg_ms, m.max_ms, m.last_ms
    );
}
