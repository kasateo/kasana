//! What Explorer learns about Kasana: `kasana://` links and the files it can open. Kasana joins
//! the "Open with" lists and never makes itself the default for any of them.

use std::path::Path;

use anyhow::Result;

use crate::registry::{Writer, delete_tree, delete_value, read_string};

const CLASSES: &str = r"Software\Classes";
const LINKS: &str = r"Software\Classes\kasana";
const APPLICATION: &str = r"Software\Classes\Applications\kasana.exe";
const KASANA: &str = r"Software\Kasana";
const CAPABILITIES: &str = r"Software\Kasana\Capabilities";
const REGISTERED: &str = r"Software\RegisteredApplications";

/// The file types Kasana plays. The last field says whether it is offered among the default apps
/// too, which leaves out `.mp4`, since most of them are videos.
const FORMATS: [(&str, &str, bool); 18] = [
    ("mp3", "MP3 Audio", true),
    ("flac", "FLAC Audio", true),
    ("m4a", "MPEG-4 Audio", true),
    ("mp4", "MPEG-4 Audio", false),
    ("aac", "AAC Audio", true),
    ("ogg", "Ogg Audio", true),
    ("oga", "Ogg Audio", true),
    ("opus", "Opus Audio", true),
    ("wav", "WAVE Audio", true),
    ("aiff", "AIFF Audio", true),
    ("aif", "AIFF Audio", true),
    ("aifc", "AIFF-C Audio", true),
    ("webm", "WebM Audio", true),
    ("mka", "Matroska Audio", true),
    ("wv", "WavPack Audio", true),
    ("ape", "Monkey's Audio", true),
    ("m3u", "Playlist", true),
    ("m3u8", "Playlist", true),
];

pub fn register(exe: &Path) -> Result<()> {
    let icon = format!("{},0", exe.display());
    let open = format!("\"{}\" \"%1\"", exe.display());
    let write = |key: &str, name: &str, value: &str| -> Result<()> {
        Ok(Writer::open(key)?.string(name, value)?)
    };

    write(LINKS, "", "URL:Kasana")?;
    write(LINKS, "URL Protocol", "")?;
    write(&format!(r"{LINKS}\DefaultIcon"), "", &icon)?;
    write(&format!(r"{LINKS}\shell\open\command"), "", &open)?;

    write(CAPABILITIES, "ApplicationName", "Kasana")?;
    write(CAPABILITIES, "ApplicationDescription", "Music player")?;
    write(CAPABILITIES, "ApplicationIcon", &icon)?;
    write(REGISTERED, "Kasana", CAPABILITIES)?;

    // with this model Explorer starts Kasana once with every chosen file, not once a file
    write(APPLICATION, "FriendlyAppName", "Kasana")?;
    write(APPLICATION, "MultiSelectModel", "Player")?;
    write(&format!(r"{APPLICATION}\shell\open\command"), "", &open)?;

    for (extension, name, offered) in FORMATS {
        let class = format!("Kasana.{extension}");
        let key = format!(r"{CLASSES}\{class}");
        write(&key, "", name)?;
        write(&key, "MultiSelectModel", "Player")?;
        write(&format!(r"{key}\DefaultIcon"), "", &icon)?;
        write(&format!(r"{key}\shell\open\command"), "", &open)?;
        write(
            &format!(r"{CLASSES}\.{extension}\OpenWithProgids"),
            &class,
            "",
        )?;
        write(
            &format!(r"{APPLICATION}\SupportedTypes"),
            &format!(".{extension}"),
            "",
        )?;
        if offered {
            write(
                &format!(r"{CAPABILITIES}\FileAssociations"),
                &format!(".{extension}"),
                &class,
            )?;
        }
    }
    tell();
    Ok(())
}

/// Takes everything back, unless another copy of Kasana registered itself since.
pub fn forget(exe: &Path) {
    let ours = read_string(&format!(r"{LINKS}\shell\open\command"), "").is_some_and(|command| {
        let path = exe.display().to_string().to_lowercase();
        command.to_lowercase().contains(&path)
    });
    if !ours {
        return;
    }
    for key in [LINKS, APPLICATION, KASANA] {
        delete_tree(key);
    }
    delete_value(REGISTERED, "Kasana");
    for (extension, ..) in FORMATS {
        delete_tree(&format!(r"{CLASSES}\Kasana.{extension}"));
        delete_value(
            &format!(r"{CLASSES}\.{extension}\OpenWithProgids"),
            &format!("Kasana.{extension}"),
        );
    }
    tell();
}

/// Tells Explorer to read the file types again.
fn tell() {
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    // SAFETY: this event takes no items.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        );
    }
}
