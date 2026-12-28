pub mod autolaunch;
pub mod self_update;
pub mod shell;
pub mod tools;
pub mod wallpaper;

pub use autolaunch::{render_launch_agent_plist, set_auto_launch};
pub use self_update::{apply_hot_update_and_prepare_restart, launch_installer};
pub use shell::{open_external_url, open_path, show_item_in_folder};
pub use tools::{
    find_bundled_tool, find_random_exe, is_windows_only_tools_supported, random_install_dir,
    spawn_detached, ToolLaunchError,
};
pub use wallpaper::{build_macos_wallpaper_script, set_desktop_wallpaper};
