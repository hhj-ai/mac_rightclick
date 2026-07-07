#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WpsFamily {
    Writer,
    Spreadsheet,
    Presentation,
    Pdf,
    Text,
    Other,
}

impl WpsFamily {
    pub fn as_str(self) -> &'static str {
        match self {
            WpsFamily::Writer => "writer",
            WpsFamily::Spreadsheet => "spreadsheet",
            WpsFamily::Presentation => "presentation",
            WpsFamily::Pdf => "pdf",
            WpsFamily::Text => "text",
            WpsFamily::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WpsFileType {
    pub extension: &'static str,
    pub family: WpsFamily,
    pub description: &'static str,
    pub creatable: bool,
}

pub fn default_wps_file_types() -> Vec<WpsFileType> {
    vec![
        WpsFileType {
            extension: "doc",
            family: WpsFamily::Writer,
            description: "Microsoft Word 97-2003 document",
            creatable: false,
        },
        WpsFileType {
            extension: "docx",
            family: WpsFamily::Writer,
            description: "Microsoft Word document",
            creatable: true,
        },
        WpsFileType {
            extension: "docm",
            family: WpsFamily::Writer,
            description: "Microsoft Word macro-enabled document",
            creatable: false,
        },
        WpsFileType {
            extension: "dot",
            family: WpsFamily::Writer,
            description: "Microsoft Word 97-2003 template",
            creatable: false,
        },
        WpsFileType {
            extension: "dotx",
            family: WpsFamily::Writer,
            description: "Microsoft Word template",
            creatable: false,
        },
        WpsFileType {
            extension: "dotm",
            family: WpsFamily::Writer,
            description: "Microsoft Word macro-enabled template",
            creatable: false,
        },
        WpsFileType {
            extension: "rtf",
            family: WpsFamily::Writer,
            description: "Rich Text Format",
            creatable: false,
        },
        WpsFileType {
            extension: "wps",
            family: WpsFamily::Writer,
            description: "WPS document",
            creatable: false,
        },
        WpsFileType {
            extension: "wpt",
            family: WpsFamily::Writer,
            description: "WPS template document",
            creatable: false,
        },
        WpsFileType {
            extension: "txt",
            family: WpsFamily::Text,
            description: "Plain text",
            creatable: true,
        },
        WpsFileType {
            extension: "xls",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel 97-2004 workbook",
            creatable: false,
        },
        WpsFileType {
            extension: "xlsx",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel workbook",
            creatable: true,
        },
        WpsFileType {
            extension: "xlsm",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel macro-enabled workbook",
            creatable: false,
        },
        WpsFileType {
            extension: "xlt",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel workbook template",
            creatable: false,
        },
        WpsFileType {
            extension: "xltx",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel template",
            creatable: false,
        },
        WpsFileType {
            extension: "xltm",
            family: WpsFamily::Spreadsheet,
            description: "Microsoft Excel macro-enabled template",
            creatable: false,
        },
        WpsFileType {
            extension: "csv",
            family: WpsFamily::Spreadsheet,
            description: "Comma separated spreadsheet",
            creatable: false,
        },
        WpsFileType {
            extension: "prn",
            family: WpsFamily::Spreadsheet,
            description: "Space separated spreadsheet",
            creatable: false,
        },
        WpsFileType {
            extension: "et",
            family: WpsFamily::Spreadsheet,
            description: "WPS Et workbook",
            creatable: false,
        },
        WpsFileType {
            extension: "ett",
            family: WpsFamily::Spreadsheet,
            description: "WPS Et template",
            creatable: false,
        },
        WpsFileType {
            extension: "ppt",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint 97-2003 presentation",
            creatable: false,
        },
        WpsFileType {
            extension: "pptx",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint presentation",
            creatable: true,
        },
        WpsFileType {
            extension: "pptm",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint macro-enabled presentation",
            creatable: false,
        },
        WpsFileType {
            extension: "pps",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint slide show",
            creatable: false,
        },
        WpsFileType {
            extension: "ppsx",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint slide show",
            creatable: false,
        },
        WpsFileType {
            extension: "ppsm",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint macro-enabled slide show",
            creatable: false,
        },
        WpsFileType {
            extension: "pot",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint 97-2003 template",
            creatable: false,
        },
        WpsFileType {
            extension: "potx",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint template",
            creatable: false,
        },
        WpsFileType {
            extension: "potm",
            family: WpsFamily::Presentation,
            description: "Microsoft PowerPoint macro-enabled template",
            creatable: false,
        },
        WpsFileType {
            extension: "dps",
            family: WpsFamily::Presentation,
            description: "WPS presentation",
            creatable: false,
        },
        WpsFileType {
            extension: "dpt",
            family: WpsFamily::Presentation,
            description: "WPS presentation template",
            creatable: false,
        },
        WpsFileType {
            extension: "pdf",
            family: WpsFamily::Pdf,
            description: "PDF document",
            creatable: true,
        },
        WpsFileType {
            extension: "ofd",
            family: WpsFamily::Pdf,
            description: "OFD document",
            creatable: false,
        },
    ]
}
