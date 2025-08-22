use std::sync::{Arc, Mutex};

use poem::{EndpointExt, Route, Server, get, listener::TcpListener, post};
use store::store::Store;

use crate::routes::{
    user::{sign_in, sign_up},
    website::{create_website, get_website},
};

pub mod request_input;
pub mod request_output;
pub mod routes;

#[tokio::main(flavor = "multi_thread")]
async fn main() -> Result<(), std::io::Error> {
    let s = Arc::new(Mutex::new(Store::new().unwrap()));
    //specify the business details of our app
    let app = Route::new()
        .at("/website/:website_id", get(get_website))
        .at("/website", post(create_website))
        .at("/user/sign-up", post(sign_up))
        .at("/user/sign-in", post(sign_in))
        .data(s);

    //creates and run the http server
    Server::new(TcpListener::bind("0.0.0.0:3000"))
        .name("hello-world")
        .run(app)
        .await
}
