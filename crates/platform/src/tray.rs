//! The notification area icon of the resident RustyFiles (Windows: `windows/tray.rs`): what it can
//! ask of RustyFiles.

/// What the icon or its menu asks for; queued for the UI thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Open a new window
    Open,
    /// Switch "Open folders in RustyFiles" (the setting) on or off
    ToggleTakeover,
    /// Quit RustyFiles
    Quit,
    /// Show the update that was found (its notes and Download)
    Update,
}
