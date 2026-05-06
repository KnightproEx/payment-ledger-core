use proto::auth;
use sqlx::Type;
use tonic::Status;

#[derive(sqlx::FromRow)]
pub struct CredentialsDto {
    pub subject_id: uuid::Uuid,
    pub password_hash: String,
}

#[derive(Debug, Type, Clone)]
#[sqlx(type_name = "subject_type", rename_all = "UPPERCASE")]
pub enum SubjectType {
    User,
    Admin,
}

impl SubjectType {
    pub fn as_str_name(&self) -> &'static str {
        match self {
            SubjectType::User => "USER",
            SubjectType::Admin => "ADMIN",
        }
    }
}

impl TryFrom<i32> for SubjectType {
    type Error = Status;

    fn try_from(value: i32) -> Result<Self, Self::Error> {
        let proto = auth::SubjectType::try_from(value)
            .map_err(|_| Status::invalid_argument("Invalid subject_type"))?;

        match proto {
            auth::SubjectType::User => Ok(SubjectType::User),
            auth::SubjectType::Admin => Ok(SubjectType::Admin),
        }
    }
}
