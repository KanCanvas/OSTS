use std::process::Child;

pub struct ProcessStatus {
    pub frontend_server: bool,
    pub backend_server: bool,
    pub frontend_tunnel: bool,
    pub backend_tunnel: bool,
}

// Функция проверки работоспособности процесса не завершивщейся программы Unit
pub fn check_process_without_completing_program(frontend_server: &mut Child, backend_server: &mut Child, frontend_tunnel: &mut Child, backend_tunnel: &mut Child) -> ProcessStatus {
    let forntend_server_status = match frontend_server.try_wait() {
        Ok(Some(status)) => false,
        
        Ok(None) => true,
    
        Err(error) => false,
    };

    let backend_server_status = match backend_server.try_wait() {
        Ok(Some(status)) => false,
    
        Ok(None) => true,
    
        Err(error) => false,
    };

    let forntend_tunnel_status = match frontend_tunnel.try_wait() {
        Ok(Some(status)) => false,
    
        Ok(None) => true,
    
        Err(error) => false,
    };

    let backend_tunnel_status = match backend_tunnel.try_wait() {
        Ok(Some(status)) => false,
    
        Ok(None) => true,
    
        Err(error) => false,
    };

    ProcessStatus {
        frontend_server: forntend_server_status,
        backend_server: backend_server_status,
        frontend_tunnel: forntend_tunnel_status,
        backend_tunnel: backend_tunnel_status,
    }
}