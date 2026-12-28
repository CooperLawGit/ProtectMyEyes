fn main() {
    for file in [
        "app.rc",
        "app.manifest",
        "assets/ProtectMyEyes.ico",
        "THIRD-PARTY-NOTICES.txt",
    ] {
        println!("cargo:rerun-if-changed={file}");
    }
    embed_resource::compile("app.rc", embed_resource::NONE)
        .manifest_required()
        .unwrap();
}
