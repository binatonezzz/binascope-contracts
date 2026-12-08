use soroban_sdk::contracterror;

/// Errors returned by the SorobanScope `registry` contract.
///
/// The numeric discriminants are part of the public ABI: the indexer and the
/// TypeScript bindings rely on them, so **do not renumber** existing variants.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum RegistryError {
    /// `initialize` has not been called yet.
    NotInitialized = 1,
    /// `initialize` was already called.
    AlreadyInitialized = 2,
    /// No entry exists for the requested id.
    NotFound = 3,
    /// The caller is not allowed to perform this action.
    Unauthorized = 4,
    /// `name` must not be empty.
    EmptyName = 5,
    /// `name` exceeds the maximum length.
    NameTooLong = 6,
    /// `source_url` exceeds the maximum length.
    UriTooLong = 7,
    /// The caller is not the current owner of the entry.
    NotOwner = 8,
    /// The new owner is the same as the current owner.
    SameOwner = 9,
    /// The configured registration fee is invalid (negative).
    InvalidFee = 10,
    /// A counter or id arithmetic operation overflowed.
    Overflow = 11,
}
