use utoipa::OpenApi;
use crate::schema::application::Application;
use crate::routes::application::*;

#[derive(OpenApi)]
#[openapi(
    paths(
        create_application,
        get_application,
        update_application,
        delete_application,
        list_applications
    ),
    components(schemas(Application))
)]
pub struct ApiDoc;