// Esconde a janela de console extra no Windows em versão final.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            if let Some(janela) = app.get_webview_window("main")
                && let Some(monitor) = janela.current_monitor()?
            {
                let escala = monitor.scale_factor();
                let tamanho = monitor.work_area().size;
                if f64::from(tamanho.width) / escala < 1280.0
                    || f64::from(tamanho.height) / escala < 800.0
                {
                    janela.maximize()?;
                }
            }
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o app Atlas Ferramentas");
}
