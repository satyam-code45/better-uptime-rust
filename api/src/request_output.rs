use serde::{Deserialize, Serialize};


#[derive(Serialize,Deserialize)]
pub struct  CreateWebsitesOutput {
   pub id: String
}

#[derive(Serialize,Deserialize)]
pub struct  CreateUserOutput {
   pub id: String
}

#[derive(Serialize,Deserialize)]
pub struct  SignInUserOutput {
   pub jwt: String
}

#[derive(Serialize,Deserialize)]
pub struct  GetWebsiteOutput {
   pub url: String
}