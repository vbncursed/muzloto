use tonic::{Request, Status};

pub(super) fn header<'a, T>(request: &'a Request<T>, key: &'static str) -> Result<&'a str, Status> {
    request
        .metadata()
        .get(key)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| Status::unauthenticated("Missing credentials"))
}

pub(super) fn validate_hex(value: &str, length: usize) -> Result<(), Status> {
    if value.len() != length
        || !value
            .bytes()
            .all(|v| v.is_ascii_hexdigit() && !v.is_ascii_uppercase())
    {
        return Err(Status::unauthenticated("Invalid credentials"));
    }
    Ok(())
}

pub(super) fn session<T>(request: &Request<T>) -> Result<&str, Status> {
    let token = header(request, "authorization")?
        .strip_prefix("Bearer ")
        .ok_or_else(|| Status::unauthenticated("Missing session"))?;
    validate_hex(token, 64)?;
    Ok(token)
}

pub(super) fn random_id() -> Result<String, Status> {
    let mut bytes = [0; 16];
    getrandom::fill(&mut bytes).map_err(|_| Status::internal("Random source unavailable"))?;
    Ok(format!("{:032x}", u128::from_be_bytes(bytes)))
}

pub(super) fn validate_id(id: &str) -> Result<(), Status> {
    if id.is_empty() || id.len() > 64 {
        return Err(Status::invalid_argument("Invalid request ID"));
    }
    Ok(())
}

pub(super) fn player_name(input: &str) -> Result<String, Status> {
    let name = input.trim();
    if !(1..=24).contains(&name.chars().count()) || name.chars().any(char::is_control) {
        return Err(Status::invalid_argument("Invalid player name"));
    }
    Ok(name.to_owned())
}
