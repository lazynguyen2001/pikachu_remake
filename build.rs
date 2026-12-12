fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() == "windows" {
        let img = image::open("assets/1.png").expect("Khong tim thay assets/1.png");
        let resized = img.resize_exact(128, 128, image::imageops::FilterType::Lanczos3);
        resized.save("assets/icon.ico").expect("Khong tao duoc icon.ico");

        let mut res = winres::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().expect("Loi gan icon cho file exe");
    }
}
