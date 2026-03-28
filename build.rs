fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut res = winres::WindowsResource::new();
        res.set_icon("icon.ico");
        res.set("ProductName", "Crypto Porhun Tool");
        res.set("FileDescription", "Шифрование строк и файлов");
        res.set("LegalCopyright", "2025 Porhun");
        res.set("ProductVersion", "1.0.0");
        res.compile().expect("Ошибка компиляции ресурсов Windows");
    }
}