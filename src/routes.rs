use crate::action::pages::{Seo, StandardPage};
use sturdy::routing::router::Router;

pub fn register_routes(router: &mut Router) {
    router.get(
        "/",
        StandardPage {
            path: "/",
            route_name: "landing",
            template: "landing.view",
            seo: Seo(
                "Welcome to Sturdy Framework.",
                "A new Rust web framework for the modern web.",
            ),
        },
    );
    // for page in &state.standard_pages {
    //     router.getn(page.path, page.clone(), page.route_name);
    // }
    // router.getn(
    //     "/docs",
    //     DocIndexPage {
    //         seo: Seo(
    //             "Documentation - Sturdy Framework",
    //             "Learn about the features of Sturdy Framework.",
    //         ),
    //     },
    //     "docs.index",
    // );
    //
    // for (key, doc_page) in state.doc_pages.clone().iter() {
    //     let route_name = doc_page.route_name;
    //     router.getn(
    //         format!("/docs/{}", key).as_str(),
    //         doc_page.to_owned(),
    //         route_name,
    //     );
    // }
}
