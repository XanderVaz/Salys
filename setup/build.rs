fn main() {
    println!("cargo:rerun-if-changed=../assets/salys.ico");
    println!("cargo:rerun-if-changed=../dist/Salys.exe");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../assets/salys.ico");
    let app = std::path::Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../dist/Salys.exe");
    assert!(app.exists(), "dist/Salys.exe is missing: use build.ps1");
    res.append_rc_content(&format!("1 RCDATA \"{}\"", app.display().to_string().replace('\\', "/")));
    res.set("ProductName", "Salys");
    res.set("FileDescription", "Salys Setup");
    res.set("CompanyName", "Salys");
    res.set("LegalCopyright", "Copyright (C) 2026 Salys; (C) 2026 madriztra. MIT License.");
    res.set("OriginalFilename", "Salys-Setup.exe");
    // Without this manifest Windows assumes that "setup" needs admin rights; Salys installs per user. The
    // supportedOS list also strengthens the file's identity, so that it is less easily misjudged.
    res.set_manifest(
        r#"<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
<trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges>
<requestedExecutionLevel level="asInvoker" uiAccess="false"/>
</requestedPrivileges></security></trustInfo>
<compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application>
<supportedOS Id="{35138b9a-5d96-4fbd-8e2d-a2440225f93a}"/>
<supportedOS Id="{4a2f28e3-53b9-4441-ba9c-d69d4a4a6e38}"/>
<supportedOS Id="{1f676c76-80e1-4239-95bb-83d0f6d0da78}"/>
<supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}"/>
</application></compatibility></assembly>"#,
    );
    res.compile().expect("gagal menanam resource ke exe");
}
