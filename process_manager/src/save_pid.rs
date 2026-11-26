
// Функция сохранения PID в storage.json
pub fn save_pid(pid: u32) {
    let mut data = std::fs::read_to_string("storage.json").unwrap();

    let new_data = if data.contains("\"pids\": []") {
        data.replace(
            "\"pids\": []",
            &format!("\"pids\": [{}]", pid)
        )
    } else {
        data.replace(
            "\"pids\": [",
            &format!("\"pids\": [\n        {},", pid)
        )
    };
    
    std::fs::write("storage.json", new_data).unwrap();
}