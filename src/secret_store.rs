use secret_service::{
    EncryptionType,
    blocking::{Collection, Item, SecretService},
};
use std::collections::HashMap;
use std::error::Error;
use std::fmt;

const APPLICATION: &str = match option_env!("CRUMBS_APP_ID") {
    Some(app_id) => app_id,
    None => "io.github.networkoctopus.Crumbs",
};
const APPLICATION_NAME: &str = match option_env!("CRUMBS_APP_NAME") {
    Some(app_name) => app_name,
    None => "Crumbs",
};
const KIND_PASSWORD: &str = "pbs-password";

#[derive(Clone, Debug, Default)]
pub struct SecretStore;

impl SecretStore {
    pub fn new() -> Self {
        Self
    }

    pub fn store_pbs_password(
        &self,
        server_name: &str,
        repository: &str,
        password: &str,
    ) -> Result<(), SecretError> {
        if password.is_empty() {
            return Ok(());
        }
        let service = SecretService::connect(EncryptionType::Dh)?;
        let collection = service.get_default_collection()?;
        unlock_collection(&collection)?;
        let label = format!("{APPLICATION_NAME} password for {server_name}");
        let attributes = password_attributes(server_name, repository);

        // CreateItem with replace=true is the Secret Service operation for atomically
        // updating an item with matching attributes. It avoids modifying a possibly
        // locked existing item one property at a time.
        if let Err(error) = collection.create_item(
            &label,
            attributes.clone(),
            password.as_bytes(),
            true,
            "text/plain",
        ) {
            // A Secret Service may relock a collection at any time. Retry once if
            // that happened between unlocking it and storing the item.
            if !collection.is_locked()? {
                return Err(error.into());
            }
            unlock_collection(&collection)?;
            collection.create_item(&label, attributes, password.as_bytes(), true, "text/plain")?;
        }
        Ok(())
    }

    pub fn get_pbs_password(
        &self,
        server_name: &str,
        repository: &str,
    ) -> Result<Option<String>, SecretError> {
        let service = SecretService::connect(EncryptionType::Dh)?;
        let search = service.search_items(password_attributes(server_name, repository))?;
        let mut items = search.unlocked;
        if items.is_empty() && !search.locked.is_empty() {
            let locked_refs = search.locked.iter().collect::<Vec<_>>();
            service.unlock_all(&locked_refs)?;
            items = service
                .search_items(password_attributes(server_name, repository))?
                .unlocked;
        }
        if let Some(item) = items.first() {
            unlock_item(item)?;
            let secret = match item.get_secret() {
                Ok(secret) => secret,
                Err(error) => {
                    if !item.is_locked()? {
                        return Err(error.into());
                    }
                    unlock_item(item)?;
                    item.get_secret()?
                }
            };
            return String::from_utf8(secret)
                .map(Some)
                .map_err(|error| SecretError::Utf8(error.to_string()));
        }
        Ok(None)
    }

    pub fn delete_pbs_password(
        &self,
        server_name: &str,
        repository: &str,
    ) -> Result<(), SecretError> {
        let service = SecretService::connect(EncryptionType::Dh)?;
        let search = service.search_items(password_attributes(server_name, repository))?;
        for item in search.unlocked.into_iter().chain(search.locked.into_iter()) {
            unlock_item(&item)?;
            if let Err(error) = item.delete() {
                if !item.is_locked()? {
                    return Err(error.into());
                }
                unlock_item(&item)?;
                item.delete()?;
            }
        }
        Ok(())
    }
}

fn unlock_collection(collection: &Collection<'_>) -> Result<(), secret_service::Error> {
    if collection.is_locked()? {
        collection.unlock()?;
    }
    collection.ensure_unlocked()
}

fn unlock_item(item: &Item<'_>) -> Result<(), secret_service::Error> {
    if item.is_locked()? {
        item.unlock()?;
    }
    item.ensure_unlocked()
}

fn password_attributes<'a>(server_name: &'a str, repository: &'a str) -> HashMap<&'a str, &'a str> {
    HashMap::from([
        ("application", APPLICATION),
        ("kind", KIND_PASSWORD),
        ("server-name", server_name),
        ("repository", repository),
    ])
}

#[derive(Debug)]
pub enum SecretError {
    Service(secret_service::Error),
    Utf8(String),
}

impl fmt::Display for SecretError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Service(error) => write!(formatter, "Secret Service failed: {error}"),
            Self::Utf8(error) => write!(formatter, "stored secret is not valid text: {error}"),
        }
    }
}

impl Error for SecretError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Service(error) => Some(error),
            Self::Utf8(_) => None,
        }
    }
}

impl From<secret_service::Error> for SecretError {
    fn from(error: secret_service::Error) -> Self {
        Self::Service(error)
    }
}
