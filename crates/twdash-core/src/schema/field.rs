//! Field descriptors, generated per dataset into `presentation` and `models::stations`.

/// How a dataset field is displayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Integer,
    Timestamp,
    Date,
    Boolean,
    /// A county code shown as the county name.
    County,
    /// Coordinates and image geometry: kept for charts and images, never listed.
    Hidden,
}

/// One displayable field of a dataset row.
#[derive(Clone, Copy, Debug)]
pub struct Field {
    pub key: &'static str,
    pub label: &'static str,
    pub unit: &'static str,
    pub kind: Kind,
    /// Code values and their labels, such as `("sale", "買賣")`.
    pub values: &'static [(&'static str, &'static str)],
}

pub const fn field(
    key: &'static str,
    label: &'static str,
    unit: &'static str,
    kind: Kind,
    values: &'static [(&'static str, &'static str)],
) -> Field {
    Field {
        key,
        label,
        unit,
        kind,
        values,
    }
}
