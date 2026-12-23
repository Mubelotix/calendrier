#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum Day {
    Regular(RegularDay),
    Sansculottide(SansculottideDay),
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum RegularDay {
    Primedi,
    Duodi,
    Tridi,
    Quartidi,
    Quintidi,
    Sextidi,
    Septidi,
    Octidi,
    Nonidi,
    Décadi,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub enum SansculottideDay {
    Vertu,
    Génie,
    Travail,
    Opinion,
    Récompenses,
    Révolution,
}

impl RegularDay {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Primedi => "Primidi",
            Self::Duodi => "Duodi",
            Self::Tridi => "Tridi",
            Self::Quartidi => "Quartidi",
            Self::Quintidi => "Quintidi",
            Self::Sextidi => "Sextidi",
            Self::Septidi => "Septidi",
            Self::Octidi => "Octidi",
            Self::Nonidi => "Nonidi",
            Self::Décadi => "Décadi",
        }
    }

    pub const fn name_lc(&self) -> &'static str {
        match self {
            Self::Primedi => "primidi",
            Self::Duodi => "duodi",
            Self::Tridi => "tridi",
            Self::Quartidi => "quartidi",
            Self::Quintidi => "quintidi",
            Self::Sextidi => "sextidi",
            Self::Septidi => "septidi",
            Self::Octidi => "octidi",
            Self::Nonidi => "nonidi",
            Self::Décadi => "décadi",
        }
    }

    /// Returns identifier from 1 to 10
    pub const fn num(&self) -> i64 {
        match self {
            Self::Primedi => 1,
            Self::Duodi => 2,
            Self::Tridi => 3,
            Self::Quartidi => 4,
            Self::Quintidi => 5,
            Self::Sextidi => 6,
            Self::Septidi => 7,
            Self::Octidi => 8,
            Self::Nonidi => 9,
            Self::Décadi => 10,
        }
    }

    /// Returns identifier from 0 to 9
    pub const fn num0(&self) -> i64 {
        self.num() - 1
    }

    /// # Panics
    ///
    /// Panics if `num0` is greater than 9.
    pub fn from_num0(num0: i64) -> Self {
        match num0 {
            0 => Self::Primedi,
            1 => Self::Duodi,
            2 => Self::Tridi,
            3 => Self::Quartidi,
            4 => Self::Quintidi,
            5 => Self::Sextidi,
            6 => Self::Septidi,
            7 => Self::Octidi,
            8 => Self::Nonidi,
            9 => Self::Décadi,
            _ => panic!("Invalid regular day number: {}", num0),
        }
    }

    /// # Panics
    ///
    /// Panics if `num` is greater than 10 or less than 1.
    pub fn from_num(num: i64) -> Self {
        Self::from_num0(num - 1)
    }
}

impl core::fmt::Display for RegularDay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl SansculottideDay {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Vertu => "Jour de la vertu",
            Self::Génie => "Jour du génie",
            Self::Travail => "Jour du travail",
            Self::Opinion => "Jour de l'opinion",
            Self::Récompenses => "Jour des récompenses",
            Self::Révolution => "Jour de la Révolution",
        }
    }

    pub const fn name_lc(&self) -> &'static str {
        match self {
            Self::Vertu => "jour de la vertu",
            Self::Génie => "jour du génie",
            Self::Travail => "jour du travail",
            Self::Opinion => "jour de l'opinion",
            Self::Récompenses => "jour des récompenses",
            Self::Révolution => "jour de la Révolution",
        }
    }

    /// Returns identifier from 1 to 6
    pub const fn num(&self) -> i64 {
        match self {
            Self::Vertu => 1,
            Self::Génie => 2,
            Self::Travail => 3,
            Self::Opinion => 4,
            Self::Récompenses => 5,
            Self::Révolution => 6,
        }
    }

    /// Returns identifier from 0 to 5
    pub const fn num0(&self) -> i64 {
        self.num() - 1
    }

    /// # Panics
    ///
    /// Panics if `num0` is greater than 5.
    pub fn from_num0(num0: i64) -> Self {
        match num0 {
            0 => Self::Vertu,
            1 => Self::Génie,
            2 => Self::Travail,
            3 => Self::Opinion,
            4 => Self::Récompenses,
            5 => Self::Révolution,
            _ => panic!("Invalid Sansculottide day number: {}", num0),
        }
    }

    /// # Panics
    ///
    /// Panics if `num` is greater than 6 or less than 1.
    pub fn from_num(num: i64) -> Self {
        Self::from_num0(num - 1)
    }
}

impl core::fmt::Display for SansculottideDay {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{}", self.name())
    }
}

impl Day {
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Regular(day) => day.name(),
            Self::Sansculottide(day) => day.name(),
        }
    }

    pub const fn name_lc(&self) -> &'static str {
        match self {
            Self::Regular(day) => day.name_lc(),
            Self::Sansculottide(day) => day.name_lc(),
        }
    }

    /// Returns identifier from 1 to 10
    pub const fn num(&self) -> i64 {
        match self {
            Self::Regular(day) => day.num(),
            Self::Sansculottide(day) => day.num(),
        }
    }

    /// Returns identifier from 0 to 9
    pub const fn num0(&self) -> i64 {
        match self {
            Self::Regular(day) => day.num0(),
            Self::Sansculottide(day) => day.num0(),
        }
    }
}

impl core::fmt::Display for Day {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Regular(day) => write!(f, "{}", day),
            Self::Sansculottide(day) => write!(f, "{}", day),
        }
    }
}
