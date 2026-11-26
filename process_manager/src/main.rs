use std::process::Command;

mod process;
mod save_pid;

fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(String::as_str) {

        Some("start") => {

            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let frontend_port = args.get(3)
                .expect("Frontend port is required");

            let backend_path = args.get(4)
                .expect("Backend path is required");

            let backend_port = args.get(5)
                .expect("Backend port is required");
            

            let frontend_server = Command::new("powershell.exe")
                .args([
                    "-NoExit",
                    "-Command",
                    "npm run dev"
                ])
                .current_dir(frontend_path)
                .spawn()
                .expect("Failed to start PowerShell");

            println!("PowerShell PID: {}", frontend_server.id());

            let pid = frontend_server.id();

            save_pid::save_pid(pid);

            std::mem::forget(frontend_server);

            let backend_server = Command::new("powershell.exe")
                    .args([
                        "-NoExit",
                        "-Command",
                        "npm run dev"
                    ])
                    .current_dir(backend_path)
                    .spawn()
                    .expect("Failed to start backend");

            save_pid::save_pid(backend_server.id());

            std::mem::forget(backend_server);

            let frontend_tunnel = Command::new("powershell.exe")
                    .args([
                        "-NoExit",
                        "-Command",
                        &format!("ngrok http {}", frontend_port)
                    ])
                    .spawn()
                    .expect("Failed to start frontend ngrok");

            let ngrok_pid = frontend_tunnel.id();
            
            save_pid::save_pid(ngrok_pid);

            std::mem::forget(frontend_tunnel);

            let backend_tunnel = Command::new("powershell.exe")
                        .args([
                            "-NoExit",
                            "-Command",
                            &format!("ngrok http {}", backend_port)
                        ])
                        .spawn()
                        .expect("Failed to start backend ngrok");

            save_pid::save_pid(backend_tunnel.id());

            std::mem::forget(backend_tunnel);
        }

        Some("kill") => {
            let pid: u32 = args[2]
                .parse()
                .expect("Invalid PID");

            process::kill_process(pid);
        }

        _ => {
            println!("Available commands: start, kill");
        }
    }
}