pub struct OffsetDateTime;

pub mod format_description {
    pub mod parse {
        pub mod format_item {
            trait ModifierValue {
                type Type;
            }

            #[derive(Default, Clone, Copy)]
            enum HourBase {
                #[allow(unused)]
                Twelve,
                #[default]
                TwentyFour,
            }
            impl ModifierValue for HourBase {
                type Type = bool;
            }
            impl From<HourBase> for <HourBase as ModifierValue>::Type {
                fn from(modifier: HourBase) -> Self {
                    match modifier {
                        HourBase::Twelve => true,
                        HourBase::TwentyFour => false,
                    }
                }
            }
        }
    }
}
