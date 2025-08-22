use std::sync::{Arc, Mutex};


use poem::{handler, web::{Data, Json}};
use store::store::Store;

use crate::{
    request_input::{CreateUserInput, SignInUserInput},
    request_output::{CreateUserOutput,  SignInUserOutput},
};

#[handler]
pub fn sign_up(
    Json(data): Json<CreateUserInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<CreateUserOutput> {
    let mut locked_s = s.lock().unwrap();
    let id = locked_s
        .sign_up(data.username, data.password, data.email)
        .unwrap();

    let response = CreateUserOutput { id };
    Json(response)
}

#[handler]
pub fn sign_in(
    Json(data): Json<SignInUserInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<SignInUserOutput> {
    let mut locked_s = s.lock().unwrap();
    let _exists = locked_s.sign_in(data.email, data.password).unwrap();

    let response = SignInUserOutput {
        jwt: String::from("Satyam"),
    };
    Json(response)
}