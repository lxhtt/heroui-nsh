fn main() {
    env_logger::init();
    nsh_platform_linux::run_app(heroui_nsh_gallery::GalleryApp);
}
