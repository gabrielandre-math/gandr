// Sem janela de terminal junto do app no Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    gandr_desktop::rodar();
}
