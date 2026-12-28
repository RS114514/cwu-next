pub mod autolaunch;
pub mod self_update;
pub mod shell;
pub mod tools;
pub mod wallpaper;

pub use autolaunch::set_auto_launch;
pub use self_update::{apply_hot_update_and_prepare_restart, launch_installer};
pub use shell::{open_external_url, open_path, show_item_in_folder};
pub use tools::{
    find_bundled_tool, find_random_exe, random_install_dir, spawn_detached, ToolLaunchError,
};
pub use wallpaper::set_desktop_wallpaper;
