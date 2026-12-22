use syn::{GenericArgument, PathArguments, Type};

/// The name of the last part of a type path, such as `Vec` for `std::vec::Vec<u8>`.
pub(crate) fn name(ty: &Type) -> Option<String> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|part| part.ident.to_string()),
        _ => None,
    }
}

/// The type arguments of the last part of a type path.
pub(crate) fn arguments(ty: &Type) -> Vec<&Type> {
    let Type::Path(path) = ty else {
        return Vec::new();
    };
    let Some(PathArguments::AngleBracketed(found)) =
        path.path.segments.last().map(|part| &part.arguments)
    else {
        return Vec::new();
    };
    found
        .args
        .iter()
        .filter_map(|argument| match argument {
            GenericArgument::Type(ty) => Some(ty),
            _ => None,
        })
        .collect()
}

/// The inner type of `Option<T>`.
pub(crate) fn optional(ty: &Type) -> Option<&Type> {
    (name(ty)? == "Option").then(|| arguments(ty).first().copied())?
}
