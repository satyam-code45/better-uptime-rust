use serde::{Deserialize, Serialize};


#[derive(Serialize, Deserialize)]
pub struct CreateWebsitesInput {
    pub url: String
}

#[derive(Serialize, Deserialize)]
pub struct CreateUserInput {
    pub username: String,
    pub password: String,
    pub email: String
}

#[derive(Serialize, Deserialize)]
pub struct SignInUserInput {
    pub password: String,
    pub email: String
}