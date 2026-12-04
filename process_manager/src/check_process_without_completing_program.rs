use std::process::Child;

// Функция проверки работоспособности процесса не завершивщегося программы Unit
pub fn check_process_without_completing_program(frontend_server: &mut Child, backend_server: &mut Child, frontend_tunnel: &mut Child, backend_tunnel: &mut Child) {
    match frontend_server.try_wait() {
        Ok(Some(status)) => {
            println!("Процесс завершился: {}", status);
        }
    
        Ok(None) => {
            println!("Процесс ещё работает");
        }
    
        Err(error) => {
            println!("Ошибка: {}", error);
        }
    }

    match backend_server.try_wait() {
        Ok(Some(status)) => {
            println!("Процесс завершился: {}", status);
        }
    
        Ok(None) => {
            println!("Процесс ещё работает");
        }
    
        Err(error) => {
            println!("Ошибка: {}", error);
        }
    }

    match frontend_tunnel.try_wait() {
        Ok(Some(status)) => {
            println!("Процесс завершился: {}", status);
        }
    
        Ok(None) => {
            println!("Процесс ещё работает");
        }
    
        Err(error) => {
            println!("Ошибка: {}", error);
        }
    }

    match backend_tunnel.try_wait() {
        Ok(Some(status)) => {
            println!("Процесс завершился: {}", status);
        }
    
        Ok(None) => {
            println!("Процесс ещё работает");
        }
    
        Err(error) => {
            println!("Ошибка: {}", error);
        }
    }
}