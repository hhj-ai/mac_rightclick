use mac_rightclick::wps::{default_wps_file_types, WpsFamily};

#[test]
fn default_wps_types_include_local_wps_office_families() {
    let types = default_wps_file_types();

    for extension in ["docx", "wps", "wpt"] {
        assert!(types
            .iter()
            .any(|file_type| file_type.extension == extension
                && file_type.family == WpsFamily::Writer));
    }

    for extension in ["xlsx", "et", "ett"] {
        assert!(types
            .iter()
            .any(|file_type| file_type.extension == extension
                && file_type.family == WpsFamily::Spreadsheet));
    }

    for extension in ["pptx", "dps", "dpt"] {
        assert!(types
            .iter()
            .any(|file_type| file_type.extension == extension
                && file_type.family == WpsFamily::Presentation));
    }

    for extension in ["pdf", "ofd"] {
        assert!(types.iter().any(
            |file_type| file_type.extension == extension && file_type.family == WpsFamily::Pdf
        ));
    }
}
