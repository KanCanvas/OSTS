

pub struct ProcessExaminationOS {
    pub checkOS: String,
}

pub fn examinationOS() -> ProcessExaminationOS {
    let mut data: String = String::new();

    if cfg!(target_os = "windows") {

        data = "Windows".to_string();
    }

    if cfg!(target_os = "macos") {

        data = "macOS".to_string();
    }

    ProcessExaminationOS {
        checkOS: data,
    }
}