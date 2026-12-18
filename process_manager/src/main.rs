use std::process::Command;
use std::process::Stdio;
use std::io::{BufRead, BufReader};

mod process;
mod save_pid;
mod check_process;
mod check_process_without_completing_program;
mod examinationOS;


fn main() {
    let args: Vec<String> = std::env::args().collect();

    match args.get(1).map(String::as_str) {

        // Команда для установки зависимостей npm
        Some("npm_i") => {
            let frontend_path = args.get(2).expect("Frontend path is required");
            let backend_path = args.get(3).expect("Backend path is required");

            let mut frontend_npm_install_command = Command::new("powershell.exe")
                .args([
                    "-Command",
                    "npm install"
                ])
                .current_dir(frontend_path)
                .spawn()
                .expect("Failed to run npm install");

            let mut backend_npm_install_command = Command::new("powershell.exe")
                     .args([
                    "-Command",
                    "npm install"
                ])
                .current_dir(backend_path)
                .spawn()
                .expect("Failed to run npm install");        
                
            let frontend_status = frontend_npm_install_command.wait().expect("Failed to wait for npm install");
            let backend_status = backend_npm_install_command.wait().expect("Failed to wait for npm install");

            println!("Frontend npm install status: {}", frontend_status);
            println!("Backend npm install status: {}", backend_status);

            if frontend_status.success() && backend_status.success() {
                println!("Npm install completed successfully");
            } else {
                println!("Npm install failed");
            }
        }

        // Команда для запуска локального сервера выполнявщией на среде операционной системы Windows
        Some("start") => {

            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let frontend_port = args.get(3)
                .expect("Frontend port is required");

            let backend_path = args.get(4)
                .expect("Backend path is required");

            let backend_port = args.get(5)
                .expect("Backend port is required");
            

            let mut frontend_server = Command::new("powershell.exe")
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

            let mut backend_server = Command::new("powershell.exe")
                    .args([
                        "-NoExit",
                        "-Command",
                        "npm run dev"
                    ])
                    .current_dir(backend_path)
                    .spawn()
                    .expect("Failed to start backend");

            save_pid::save_pid(backend_server.id());

            let mut frontend_tunnel = Command::new("powershell.exe")
                    .args([
                        "-NoExit",
                        "-Command",
                        &format!("ngrok http {}", frontend_port)
                    ])
                    .spawn()
                    .expect("Failed to start frontend ngrok");

            let ngrok_pid = frontend_tunnel.id();
            
            save_pid::save_pid(ngrok_pid);

            let mut backend_tunnel = Command::new("powershell.exe")
                        .args([
                            "-NoExit",
                            "-Command",
                            &format!("ngrok http {}", backend_port)
                        ])
                        .spawn()
                        .expect("Failed to start backend ngrok");

            save_pid::save_pid(backend_tunnel.id());

            // конечный цикл пока в обьекта status не станут содержимое полностью false
            loop {
                // Функция проверки работоспособности процесса не завершивщегося программы Unit
                let status = check_process_without_completing_program::check_process_without_completing_program(
                    &mut frontend_server,
                    &mut backend_server,
                    &mut frontend_tunnel,
                    &mut backend_tunnel
                );
            
                println!("{}", status.frontend_server);
                println!("{}", status.backend_server);
                println!("{}", status.frontend_tunnel);
                println!("{}", status.backend_tunnel);
            
                if !status.frontend_server
                    && !status.backend_server
                    && !status.frontend_tunnel
                    && !status.backend_tunnel
                {
                    break;
                }
            
                std::thread::sleep(std::time::Duration::from_secs(5));
            }

            std::mem::forget(frontend_server);
            std::mem::forget(backend_server);
            std::mem::forget(frontend_tunnel);
            std::mem::forget(backend_tunnel);
        }

        // Команда для запуска локального сервера выполнявщией на среде операционной системы Mac
        Some("startOCMac") => {
            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let frontend_port = args.get(3)
                .expect("Frontend port is required");

            let backend_path = args.get(4)
                .expect("Backend path is required");

            let backend_port = args.get(5)
                .expect("Backend port is required");

            let frontend_server = Command::new("zsh")
                .args([
                    "-c",
                    "npm run dev"
                ])
                .current_dir(frontend_path)
                .spawn()
                .expect("Filed to start Zsh");

            println!("Zsh PID: {}", frontend_server.id());

            let pid = frontend_server.id();

            save_pid::save_pid(pid);

            std::mem::forget(frontend_server);

            let backend_server = Command::new("zsh")
                    .args([
                        "-c",
                        "npm run dev"
                    ])
                    .current_dir(backend_path)
                    .spawn()
                    .expect("Filed to start Zhs");

            save_pid::save_pid(backend_server.id());

            std::mem::forget(backend_server);

            let frontend_tunnel = Command::new("zsh")
                    .args([
                        "-c",
                        &format!("ngrok http {}", frontend_port)
                    ])
                    .spawn()
                    .expect("Failed to start frontend ngrok");

            let ngrok_pid = frontend_tunnel.id();
            
            save_pid::save_pid(ngrok_pid);

            std::mem::forget(frontend_tunnel);

            let backend_tunnel = Command::new("zsh")
                        .args([
                            "-c",
                            &format!("ngrok http {}", backend_port)
                        ])
                        .spawn()
                        .expect("Failed to start backend ngrok");

            save_pid::save_pid(backend_tunnel.id());

            std::mem::forget(backend_tunnel);
        }

        // Команда для завершения процесса
        Some("kill") => {
            let pid: u32 = args[2]
                .parse()
                .expect("Invalid PID");

            process::kill_process(pid);
        }

        // Команды проверки работоспособности процесса 
        Some("check_process") => {
            let pid: u32 = args[2]
                .parse()
                .expect("Invalid PID");

            let saved_start_time_process: u64 = args[3]
                .parse()
                .expect("Invalid saved_start_time_process");
            
            check_process::check_process(pid, saved_start_time_process);
        }


        // Команда проверки операционной системы после запуска программы .exe или .sh
        Some("EximinationOS") => {
            let statusOS = examinationOS::examinationOS();

            println!("{}", statusOS.checkOS);
        }

        // Создание Expo GO в созданном проекте React Native
        Some("startExpoGo") => {
            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let mut frontend_server = Command::new("powershell.exe")
                .args([
                    "-NoLogo",
                    "-Command",
                    "npx install-expo-modules@latest; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; npx expo install; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; npx expo start",
                ])
                .current_dir(frontend_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("Failed to start PowerShell");

            println!("PowerShell PID: {}", frontend_server.id());

            let stdout = frontend_server.stdout.take().unwrap();

            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(data) => println!("{}", data),
                    Err(e) => println!("Error: {}", e),
                }
            }
            let status = frontend_server.wait().unwrap();

            println!("PowerShell finished: {}", status);
        }

        // Создание с нуля проекта в связке React Native и Expo GO
        Some("createProject_ReactNative_ExpoGo") => {
            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let mut frontend_server = Command::new("powershell.exe")
                .args([
                    "-NoLogo",
                    "-Command",
                    "npx create-expo-app@latest . --template blank; if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }; npx expo start",
                ])
                .current_dir(frontend_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("Failed to start PowerShell");

            println!("PowerShell PID: {}", frontend_server.id());
            let stdout = frontend_server.stdout.take().unwrap();

            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(data) => println!("{}", data),
                    Err(e) => println!("Error: {}", e),
                }
            }
            let status = frontend_server.wait().unwrap();

            println!("PowerShell finished: {}", status);
        }

        // Поднятие туннеля на Expo GO проекта на React Native
        Some("startTunnelExpoGo") => {
            let frontend_path = args.get(2)
                .expect("Frontend path is required");

            let mut frontend_tunnel = Command::new("powershell.exe")
                .args([
                    "-NoLogo",
                    "-Command",
                    "npx expo start --tunnel",
                ])
                .current_dir(frontend_path)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .expect("Failed to start PowerShell");

            println!("PowerShell PID: {}", frontend_tunnel.id());

            struct Process {
                data: String,
            };

            let stdout = frontend_tunnel.stdout.take().unwrap();

            for line in BufReader::new(stdout).lines() {
                match line {
                    Ok(data) => {
                        let process = Process {
                            data: data
                        };
                        println!("{}", process.data);
                    },
                    Err(e) => println!("Error: {}", e),
                }
            }
            let status = frontend_tunnel.wait().unwrap();

            println!("PowerShell finished: {}", status);
        }

        _ => {
            println!("Available commands: start, kill");
        }
    }
}