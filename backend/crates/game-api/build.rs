use std::{io, path::Path};

fn main() -> io::Result<()> {
    let proto_root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../proto");
    let contract = proto_root.join("muzloto/game/v1/game.proto");
    let googleapis = proto_root.join("vendor/googleapis");
    println!("cargo::rerun-if-changed={}", proto_root.display());

    tonic_prost_build::configure()
        .type_attribute(".", "#[derive(serde::Serialize, serde::Deserialize)]")
        .compile_protos(&[contract], &[proto_root, googleapis])
}
