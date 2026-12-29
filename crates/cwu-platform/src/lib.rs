pub mod autolaunch;
pub mod self_update;
pub mod shell;
pub mod system;
pub mod wallpaper;

pub use autolaunch::{render_launch_agent_plist, set_auto_launch};
pub use self_update::{apply_hot_update_and_prepare_restart, launch_installer};
pub use shell::{open_external_url, open_path, show_item_in_folder};
pub use system::supports_native_glass;
pub use wallpaper::{build_macos_wallpaper_script, set_desktop_wallpaper};
