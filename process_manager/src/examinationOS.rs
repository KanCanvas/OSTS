

pub struct ProcessExaminationOS {
    pub checkOS: String,
}

pub fn examinationOS() -> ProcessExaminationOS {
    let mut data: String = String::new();

    if cfg!(target_os = "windows") {
        println!("Windows");

        data = "Windows".to_string();
    }

    if cfg!(target_os = "macos") {
        println!("macOS");

        data = "macOS".to_string();
    }

    ProcessExaminationOS {
        checkOS: data,
    }
}