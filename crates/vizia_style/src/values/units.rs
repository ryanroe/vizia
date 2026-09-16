use crate::{AutoKeyword, CustomParseError, Length, LengthPixels, Parse, Percentage, Stretch};
use cssparser::*;
pub use morphorm::Units;

impl<'i> Parse<'i> for Units {
    fn parse<'t>(input: &mut Parser<'i, 't>) -> Result<Self, ParseError<'i, CustomParseError<'i>>> {
        let location = input.current_source_location();

        // First try absolute units (px, in, cm, etc.)
        if let Ok(length_pixels) = input.try_parse(LengthPixels::parse) {
            return Ok(Units::Pixels(length_pixels.0));
        }

        // Then try relative units and other formats
        if let Ok(length) = input.try_parse(Length::parse) {
            return match length {
                crate::Length::Value(value) => {
                    match value {
                        crate::LengthValue::Px(v) => Ok(Units::Pixels(v)),
                        crate::LengthValue::In(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_IN))
                        }
                        crate::LengthValue::Cm(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_CM))
                        }
                        crate::LengthValue::Mm(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_MM))
                        }
                        crate::LengthValue::Q(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_Q))
                        }
                        crate::LengthValue::Pt(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_PT))
                        }
                        crate::LengthValue::Pc(v) => {
                            Ok(Units::Pixels(v * crate::LengthValue::PX_PER_PC))
                        }
                        crate::LengthValue::Rem(v) => Ok(Units::Rem(v)),
                        crate::LengthValue::Em(v) => Ok(Units::Em(v)),
                        crate::LengthValue::Ex(v) => Ok(Units::Em(v * 0.5)), // ex = 0.5em
                        crate::LengthValue::Ch(_v) => Err(ParseError {
                            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                            location,
                        }),
                        crate::LengthValue::Vw(_v) => Err(ParseError {
                            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                            location,
                        }),
                        crate::LengthValue::Vh(_v) => Err(ParseError {
                            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                            location,
                        }),
                        crate::LengthValue::Vmin(_v) => Err(ParseError {
                            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                            location,
                        }),
                        crate::LengthValue::Vmax(_v) => Err(ParseError {
                            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                            location,
                        }),
                    }
                }
                crate::Length::Calc(_) => Err(ParseError {
                    kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
                    location,
                }),
            };
        }

        // Then try percentage and other simple types
        if let Ok(percentage) = input.try_parse(Percentage::parse) {
            return Ok(Units::Percentage(percentage.0));
        }

        if let Ok(stretch) = input.try_parse(Stretch::parse) {
            return Ok(Units::Stretch(stretch.0));
        }

        if let Ok(auto) = input.try_parse(AutoKeyword::parse) {
            return Ok(auto.into());
        }

        Err(ParseError {
            kind: ParseErrorKind::Custom(CustomParseError::InvalidDeclaration),
            location,
        })
    }
}

impl<'i> Parse<'i> for Vec<Units> {
    fn parse<'t>(input: &mut Parser<'i, 't>) -> Result<Self, ParseError<'i, CustomParseError<'i>>> {
        let mut values = Vec::default();
        while let Ok(val) = input.try_parse(Units::parse) {
            values.push(val);
        }

        Ok(values)
    }
}

impl From<AutoKeyword> for Units {
    fn from(_: AutoKeyword) -> Self {
        Units::Auto
    }
}

impl From<Stretch> for Units {
    fn from(stretch: Stretch) -> Self {
        Self::Stretch(stretch.0)
    }
}

impl From<Percentage> for Units {
    fn from(percentage: Percentage) -> Self {
        Self::Percentage(percentage.0)
    }
}

impl From<LengthPixels> for Units {
    fn from(length_pixels: LengthPixels) -> Self {
        Self::Pixels(length_pixels.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{LengthValue, tests::assert_parse};

    assert_parse! {
        Units, parse_units,

        ident {
            "auto" => Units::Auto,
        }

        percentage {
            Units::Percentage,
        }

        dimension {
            "px" => Units::Pixels,
            "in" => Units::Pixels(LengthValue::PX_PER_IN),
            "cm" => Units::Pixels(LengthValue::PX_PER_CM),
            "mm" => Units::Pixels(LengthValue::PX_PER_MM),
            "q" => Units::Pixels(LengthValue::PX_PER_Q),
            "pt" => Units::Pixels(LengthValue::PX_PER_PT),
            "pc" => Units::Pixels(LengthValue::PX_PER_PC),
            "rem" => Units::Rem,
            "em" => Units::Em,
            "s" => Units::Stretch,
        }
    }
}
