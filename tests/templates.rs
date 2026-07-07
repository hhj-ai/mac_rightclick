use mac_rightclick::templates::{create_template_file, zip_entry_names, WpsTemplateKind};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn temp_dir(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("mac-rightclick-{}-{}", name, std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("create temp dir");
    path
}

fn assert_unzip_accepts(path: &Path) {
    let output = Command::new("unzip")
        .arg("-t")
        .arg(path)
        .output()
        .expect("run unzip");
    assert!(
        output.status.success(),
        "unzip rejected {}: {}{}",
        path.display(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn office_templates_are_valid_zip_packages_with_expected_entries() {
    let dir = temp_dir("templates");

    let docx = dir.join("sample.docx");
    create_template_file(&docx, WpsTemplateKind::Docx).expect("create docx");
    assert_unzip_accepts(&docx);
    let docx_entries = zip_entry_names(&docx).expect("docx entries");
    assert!(docx_entries.contains(&"[Content_Types].xml".to_string()));
    assert!(docx_entries.contains(&"word/document.xml".to_string()));

    let xlsx = dir.join("sample.xlsx");
    create_template_file(&xlsx, WpsTemplateKind::Xlsx).expect("create xlsx");
    assert_unzip_accepts(&xlsx);
    let xlsx_entries = zip_entry_names(&xlsx).expect("xlsx entries");
    assert!(xlsx_entries.contains(&"xl/workbook.xml".to_string()));
    assert!(xlsx_entries.contains(&"xl/worksheets/sheet1.xml".to_string()));

    let pptx = dir.join("sample.pptx");
    create_template_file(&pptx, WpsTemplateKind::Pptx).expect("create pptx");
    assert_unzip_accepts(&pptx);
    let pptx_entries = zip_entry_names(&pptx).expect("pptx entries");
    assert!(pptx_entries.contains(&"ppt/presentation.xml".to_string()));
    assert!(pptx_entries.contains(&"ppt/slides/slide1.xml".to_string()));
}

#[test]
fn pdf_and_text_templates_are_plain_valid_files() {
    let dir = temp_dir("plain");

    let pdf = dir.join("sample.pdf");
    create_template_file(&pdf, WpsTemplateKind::Pdf).expect("create pdf");
    let pdf_bytes = fs::read(&pdf).expect("read pdf");
    assert!(pdf_bytes.starts_with(b"%PDF-1.4"));
    assert!(pdf_bytes.ends_with(b"%%EOF\n"));

    let txt = dir.join("sample.txt");
    create_template_file(&txt, WpsTemplateKind::Txt).expect("create txt");
    assert_eq!(fs::read_to_string(txt).expect("read txt"), "");
}
