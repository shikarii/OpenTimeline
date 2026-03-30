fn main() -> Result<(), Box<dyn std::error::Error>> {
    tonic_build::configure()
        .build_server(false)
        .compile_protos(
            &[
                "../../proto/foe/v1/events.proto",
                "../../proto/foe/v1/feed.proto",
                "../../proto/foe/v1/ranking.proto",
            ],
            &["../../proto"],
        )?;
    Ok(())
}
