//! What each provider's strict mode takes of JSON Schema, as its documentation read in December
//! 2026: the one place that moves when a provider's page does.

use super::Provider;

/// What a provider's strict mode takes.
pub(super) struct Rules {
    provider: Provider,
    /// The keywords it refuses or ignores, beside those none takes (`COMMON`): taken out.
    pub(super) dropped: &'static [&'static str],
    /// The formats it holds: any other is taken out.
    pub(super) formats: &'static [&'static str],
}

impl Rules {
    /// Whether every object must refuse fields it does not name.
    pub(super) fn closed(&self) -> bool {
        matches!(self.provider, Provider::OpenAi | Provider::Anthropic)
    }

    /// Whether every property must be required: one that was not may be null instead.
    pub(super) fn all_required(&self) -> bool {
        self.provider == Provider::OpenAi
    }

    /// Whether a string's `minLength` and `maxLength` are held.
    pub(super) fn lengths(&self) -> bool {
        self.provider == Provider::OpenAi
    }

    /// Whether an `anyOf` must stand alone: refused beside a `type` or `properties`, or ignored.
    pub(super) fn lone_unions(&self) -> bool {
        matches!(self.provider, Provider::Anthropic | Provider::Gemini)
    }

    /// Whether `minItems` is held only up to one.
    pub(super) fn small_min_items(&self) -> bool {
        self.provider == Provider::Anthropic
    }

    /// Whether `const` is sent as an `enum` of one value.
    pub(super) fn const_as_enum(&self) -> bool {
        self.provider == Provider::Gemini
    }
}

/// Keywords none of the three holds.
pub(super) const COMMON: [&str; 14] = [
    "not",
    "if",
    "then",
    "else",
    "dependentRequired",
    "dependentSchemas",
    "dependencies",
    "uniqueItems",
    "contains",
    "minContains",
    "maxContains",
    "patternProperties",
    "propertyNames",
    "minProperties",
];

impl Provider {
    pub(super) fn rules(self) -> Rules {
        match self {
            Provider::OpenAi => Rules {
                provider: self,
                dropped: &[
                    "allOf",
                    "maxProperties",
                    "unevaluatedProperties",
                    "unevaluatedItems",
                    "prefixItems",
                ],
                formats: &[
                    "date-time",
                    "time",
                    "date",
                    "duration",
                    "email",
                    "hostname",
                    "ipv4",
                    "ipv6",
                    "uuid",
                ],
            },
            Provider::Anthropic => Rules {
                provider: self,
                dropped: &[
                    "minimum",
                    "maximum",
                    "exclusiveMinimum",
                    "exclusiveMaximum",
                    "multipleOf",
                    "maxItems",
                    "maxProperties",
                    "unevaluatedProperties",
                    "unevaluatedItems",
                    "prefixItems",
                ],
                formats: &[
                    "date-time",
                    "time",
                    "date",
                    "duration",
                    "email",
                    "hostname",
                    "uri",
                    "ipv4",
                    "ipv6",
                    "uuid",
                ],
            },
            Provider::Gemini => Rules {
                provider: self,
                dropped: &[
                    "allOf",
                    "exclusiveMinimum",
                    "exclusiveMaximum",
                    "multipleOf",
                    "pattern",
                    "maxProperties",
                    "unevaluatedProperties",
                    "unevaluatedItems",
                ],
                formats: &["date-time", "date", "time"],
            },
        }
    }
}
