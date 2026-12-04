use sysinfo::System;

pub fn check_process(pid: u32, saved_start_time_process: u64) -> bool {
    let mut system = System::new_all().expect("Failed to initialize System");

    system.refresh_all();

    match system.process(sysinfo::Pid::from_u32(pid)) {
        Some(process) => {
            process.start_time() == saved_start_time_process
        }

        None => false
    }
}
