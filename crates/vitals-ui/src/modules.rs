//! The eight modules of the panel, in navigation order.

use vitals_ipc::Section;

use crate::i18n::Locale;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Module {
    Errors,
    Disks,
    Runners,
    Sensors,
    Startup,
    Updates,
    Network,
    Optimize,
}

impl Module {
    pub const ALL: [Self; 8] = [
        Self::Errors,
        Self::Disks,
        Self::Runners,
        Self::Sensors,
        Self::Startup,
        Self::Updates,
        Self::Network,
        Self::Optimize,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Self::Errors => "errors",
            Self::Disks => "disks",
            Self::Runners => "runners",
            Self::Sensors => "sensors",
            Self::Startup => "startup",
            Self::Updates => "updates",
            Self::Network => "network",
            Self::Optimize => "optimize",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|module| module.id() == id)
    }

    /// The section of the window that shows the module
    pub const fn section(self) -> Section {
        match self {
            Self::Errors => Section::Errors,
            Self::Disks => Section::Disks,
            Self::Runners => Section::Runners,
            Self::Sensors => Section::Sensors,
            Self::Startup => Section::Startup,
            Self::Updates => Section::Updates,
            Self::Network => Section::Network,
            Self::Optimize => Section::Optimize,
        }
    }

    pub const fn title(self, locale: Locale) -> &'static str {
        let texts = &locale.texts().modules;
        match self {
            Self::Errors => texts.errors,
            Self::Disks => texts.disks,
            Self::Runners => texts.runners,
            Self::Sensors => texts.sensors,
            Self::Startup => texts.startup,
            Self::Updates => texts.updates,
            Self::Network => texts.network,
            Self::Optimize => texts.optimize,
        }
    }

    /// The stage of the work plan (the brief, §8) that brings the module
    pub const fn stage(self) -> u32 {
        match self {
            Self::Errors => 2,
            Self::Disks => 3,
            Self::Updates => 4,
            Self::Runners => 5,
            Self::Network => 6,
            Self::Startup => 7,
            Self::Sensors => 9,
            Self::Optimize => 11,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_reads_back() {
        for module in Module::ALL {
            assert_eq!(Module::parse(module.id()), Some(module));
        }
        assert_eq!(Module::parse("nope"), None);
    }

    #[test]
    fn every_section_but_the_two_is_a_module_and_back() {
        let modules = Section::ALL
            .into_iter()
            .filter(|section| !matches!(section, Section::Overview | Section::Settings))
            .map(|section| {
                Module::parse(section.id()).unwrap_or_else(|| panic!("no module for {section:?}"))
            })
            .collect::<Vec<_>>();
        assert_eq!(modules.len(), Module::ALL.len());
        for module in Module::ALL {
            assert!(modules.contains(&module));
            assert_eq!(module.section().id(), module.id());
            assert_eq!(Section::parse(module.id()), Some(module.section()));
        }
    }
}
