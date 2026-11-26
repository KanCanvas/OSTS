
use windows_sys::Win32::System::Threading::{
    OpenProcess,
    TerminateProcess,
    WaitForSingleObject,
    PROCESS_TERMINATE,
    INFINITE,
};

use windows_sys::Win32::Foundation::CloseHandle;

const SYNCHRONIZE: u32 = 0x00100000;

pub fn kill_process(pid: u32) {
    unsafe {
        let process = OpenProcess(
            PROCESS_TERMINATE | SYNCHRONIZE,
            0,
            pid
        );

        if process.is_null() {
            println!("Не удалось открыть процесс");
            return;
        }

        println!("Процесс открыт!");

        if TerminateProcess(process, 1) == 0 {
            println!("Не удалось завершить процесс");
        } else {
            let result = WaitForSingleObject(process, INFINITE);

            if result == 0 {
                println!("PowerShell успешно завершён!");
            } else {
                println!("Ошибка ожидания завершения процесса");
            }
        }

        CloseHandle(process);
    }
}
