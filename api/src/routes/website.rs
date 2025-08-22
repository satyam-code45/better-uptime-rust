use std::sync::{Arc, Mutex};

use poem::{
    handler,
    web::{Data, Json, Path},
};
use store::store::Store;

use crate::{
    request_input::CreateWebsitesInput,
    request_output::{CreateWebsitesOutput, GetWebsiteOutput},
};

#[handler]
pub fn get_website(
    Path(id): Path<String>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<GetWebsiteOutput> {
    let mut locked_s = s.lock().unwrap();
    let website = locked_s.get_website(id).unwrap();
    Json(GetWebsiteOutput { url: website.url })
}

#[handler]
pub fn create_website(
    Json(data): Json<CreateWebsitesInput>,
    Data(s): Data<&Arc<Mutex<Store>>>,
) -> Json<CreateWebsitesOutput> {
    let mut locked_s = s.lock().unwrap();
    let website = locked_s
        .create_website(
            String::from("94879fb7-21b3-446c-9ab7-fdcd7d6e7416"),
            data.url,
        )
        .unwrap();

    let response: CreateWebsitesOutput = CreateWebsitesOutput { id: website.id };

    Json(response)
}
