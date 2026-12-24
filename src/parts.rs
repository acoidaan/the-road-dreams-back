// pieces of other cars that end up in yours

/// what you can carry from one car to another
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    /// without it nothing can be taken from a car
    Screwdriver,
    /// a small screen with everything that is around
    Radar,
    /// they reach further through the fog
    Lamps,
}

impl Part {
    pub const ALL: [Part; 3] = [Part::Screwdriver, Part::Radar, Part::Lamps];

    pub fn name(self) -> &'static str {
        match self {
            Part::Screwdriver => "SCREWDRIVER",
            Part::Radar => "RADAR",
            Part::Lamps => "FOG LAMPS",
        }
    }

    /// where to look for it
    pub fn hint(self) -> &'static str {
        match self {
            Part::Screwdriver => "THE FIRST GAS STATION",
            Part::Radar => "A CAR AFTER THE TREE",
            Part::Lamps => "A CAR AFTER THE TOLL",
        }
    }

    /// what you need to have before
    pub fn needs(self) -> Option<Part> {
        match self {
            Part::Screwdriver => None,
            Part::Radar | Part::Lamps => Some(Part::Screwdriver),
        }
    }

    pub fn taken(self) -> &'static [&'static str] {
        match self {
            Part::Screwdriver => &[
                "a screwdriver. the handle is warm.",
                "it could take something out of another car.",
                "press tab to see what is in your pockets.",
            ],
            Part::Radar => &[
                "four screws. somebody had already loosened three.",
                "it is still on. there is a dot in the middle.",
            ],
            Part::Lamps => &[
                "they come out easily.",
                "they were still looking for someone.",
            ],
        }
    }

    pub fn installed(self) -> &'static [&'static str] {
        match self {
            Part::Screwdriver => &[],
            Part::Radar => &[
                "there were four holes on the dashboard. it fits.",
                "every dot is something. it doesn't say what.",
            ],
            Part::Lamps => &["now you can see further.", "now you are seen from further."],
        }
    }
}
