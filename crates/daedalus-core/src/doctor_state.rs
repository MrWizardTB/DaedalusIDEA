//! Doctor window state: the tools this edition needs and what the last
//! probe found (see `services::doctor`). The probe is an effect
//! ([`Command::ProbeToolchains`]) the app runs on a thread at start-up and
//! when the user asks again; the status bar shows a hint while a required
//! tool is missing.

use crate::command::Command;
use crate::doctor::ToolStatus;
use crate::state::AppState;

#[derive(Debug, Default)]
pub struct DoctorState {
    /// The last probe's result; `None` before the first one finished.
    pub tools: Option<Vec<ToolStatus>>,
    pub probing: bool,
}

impl DoctorState {
    /// Required tools the last probe did not find.
    pub fn missing_required(&self) -> Vec<&ToolStatus> {
        self.tools
            .as_deref()
            .map(crate::doctor::missing_required)
            .unwrap_or_default()
    }

    /// Status-bar hint ("Missing: Cargo, Rust compiler"), empty when fine.
    pub fn hint(&self) -> String {
        let missing = self.missing_required();
        if missing.is_empty() {
            return String::new();
        }
        let names: Vec<&str> = missing.iter().map(|t| t.tool).collect();
        format!("Missing: {}", names.join(", "))
    }
}

impl AppState {
    /// Doctor commands; returns the effect for the app layer.
    pub(crate) fn doctor_command(&mut self, cmd: Command) -> Option<Command> {
        match cmd {
            Command::ProbeToolchains => {
                if self.doctor.probing {
                    return None;
                }
                self.doctor.probing = true;
                Some(Command::ProbeToolchains)
            }
            Command::ToolchainsProbed(tools) => {
                self.doctor.probing = false;
                self.doctor.tools = Some(tools);
                None
            }
            _ => None,
        }
    }

    /// Opening the Doctor probes once if nothing is known yet.
    pub(crate) fn doctor_opened(&mut self) {
        if self.doctor.tools.is_none() && !self.doctor.probing {
            self.doctor.probing = true;
            self.effects.push(Command::ProbeToolchains);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::command::WindowId;

    fn tool(name: &'static str, found: bool, required: bool) -> ToolStatus {
        ToolStatus {
            tool: name,
            exe: name,
            found,
            version: String::new(),
            path: None,
            fix_hint: if found {
                String::new()
            } else {
                format!("install {name}")
            },
            required,
        }
    }

    #[test]
    fn probe_runs_once_at_a_time_and_feeds_the_hint() {
        let mut s = AppState::default();
        assert_eq!(
            s.apply(Command::ProbeToolchains),
            [Command::ProbeToolchains]
        );
        assert!(
            s.apply(Command::ProbeToolchains).is_empty(),
            "already probing"
        );
        s.apply(Command::ToolchainsProbed(vec![
            tool("Cargo", false, true),
            tool("Ruff", false, false),
            tool("Git", true, true),
        ]));
        assert!(!s.doctor.probing);
        assert_eq!(s.doctor.hint(), "Missing: Cargo");
        // Opening the window again does not re-probe; Check again does.
        assert!(
            !s.apply(Command::ShowWindow(WindowId::Doctor))
                .contains(&Command::ProbeToolchains)
        );
        assert_eq!(s.dialog, Some(WindowId::Doctor));
        assert_eq!(
            s.apply(Command::ProbeToolchains),
            [Command::ProbeToolchains]
        );
    }

    #[test]
    fn opening_the_doctor_first_time_probes() {
        let mut s = AppState::default();
        assert!(
            s.apply(Command::ShowWindow(WindowId::Doctor))
                .contains(&Command::ProbeToolchains)
        );
        assert!(
            WindowId::Doctor.in_edition(),
            "every edition, Academy included"
        );
    }
}
