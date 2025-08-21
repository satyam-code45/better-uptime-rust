use poem::{
    Route, Server, get, handler,
    listener::TcpListener,
    post,
    web::{Json, Path},
};
use store::{ store::Store};

use crate::{request_input::{CreateUserInput, CreateWebsitesInput, SignInUserInput}, request_output::{CreateUserOutput, CreateWebsitesOutput, GetWebsiteOutput, SignInUserOutput}};

pub mod request_input;
pub mod request_output;

#[handler]
fn get_website(Path(id): Path<String>) -> Json<GetWebsiteOutput> {
    let mut s = Store::new().unwrap();
    let website = s.get_website(id).unwrap();
    Json(GetWebsiteOutput { url: website.url })
}

#[handler]
fn sign_up(Json(data): Json<CreateUserInput>) -> Json<CreateUserOutput> {
    let mut s = Store::new().unwrap();
    let id = s.sign_up(data.username, data.password, data.email).unwrap();

    let response = CreateUserOutput{
        id
    };
    Json(response)
}

#[handler]
fn sign_in(Json(data): Json<SignInUserInput>) -> Json<SignInUserOutput> {
    let mut s = Store::new().unwrap();
    let _exists = s.sign_in( data.email, data.password).unwrap();

    let response = SignInUserOutput{
        jwt: String::from("Satyam")
    };
    Json(response)
}



#[handler]
fn create_website(Json(data): Json<CreateWebsitesInput>) -> Json<CreateWebsitesOutput> {
    let mut s = Store::new().unwrap();
    let website = s.create_website(String::from("94879fb7-21b3-446c-9ab7-fdcd7d6e7416"),data.url).unwrap();

    
    let response: CreateWebsitesOutput = CreateWebsitesOutput { id:website.id };

    Json(response)
}

#[tokio::main]
async fn main() -> Result<(), std::io::Error> {
    //specify the business details of our app
    let app = Route::new()
        .at("/website/:website_id", get(get_website))
        .at("/website", post(create_website))
        .at("/user/sign-up", post(sign_up))
        .at("/user/sign-in", post(sign_in));

    //creates and run the http server
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .name("hello-world")
        .run(app)
        .await
}
