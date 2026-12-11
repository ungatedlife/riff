//! Where the menu bar menu sends people for help: Riff's page on the
//! Dialogic Tools Customer Hub, and an email to support with Riff's
//! version in the subject, so Rob knows which build someone is on.

use std::process::Command;

/// Riff's page on hub.dialogic.tools. The id in it is permanent.
pub const HUB_PAGE: &str = "https://hub.dialogic.tools/riff/";

/// mailto:support@dialogic.tools?subject=Riff%200.4.5
/// Riff's build number is its version, so the subject is just "Riff <version>".
pub fn email_url(version: &str) -> String {
    let subject = format!("Riff {}", version).replace(' ', "%20");
    format!("mailto:support@dialogic.tools?subject={}", subject)
}

/// Hand a link to the Mac to open in the browser or the mail app.
pub fn open(url: &str) {
    if let Err(e) = Command::new("/usr/bin/open").arg(url).spawn() {
        eprintln!("support: could not open {}: {}", url, e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn email_subject_names_the_version() {
        assert_eq!(
            email_url("0.4.5"),
            "mailto:support@dialogic.tools?subject=Riff%200.4.5"
        );
    }
}
