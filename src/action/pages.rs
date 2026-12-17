use crate::AppState;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use markdown::{CompileOptions, Options, to_html_with_options};
use reqwest::StatusCode;
use sea_orm::sea_query::prelude::serde_json::json;
use serde::Serialize;
use std::fs::{metadata, read_to_string};
use sturdy::action::Action;
use sturdy::app::App;
use sturdy::http::error::ErrorKind;
use sturdy::http::request::HttpRequest;
use sturdy::http::response::Response;

#[derive(Debug, Clone)]
pub struct StandardPage {
    pub path: &'static str,
    pub route_name: &'static str,
    pub template: &'static str,
    pub seo: Seo,
}

impl StandardPage {
    pub fn new(
        path: &'static str,
        route_name: &'static str,
        template: &'static str,
        seo: Seo,
    ) -> StandardPage {
        StandardPage {
            path,
            route_name,
            template,
            seo,
        }
    }
}

#[async_trait]
impl Action for StandardPage {
    async fn handle(&self, app: &App, _request: HttpRequest) -> Result<Response, ErrorKind> {
        let result = app
            .template(
                self.template,
                Some(json!({
                    "seo": {
                        "title": self.seo.0,
                        "description": self.seo.1,
                    },
                })),
            )
            .await;

        match result {
            Ok(html) => Ok(Response::html(html)),
            Err(error) => Err(ErrorKind::http(
                StatusCode::INTERNAL_SERVER_ERROR,
                Some(error.to_string()),
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DocIndexPage {
    pub seo: Seo,
}

#[async_trait]
impl Action for DocIndexPage {
    async fn handle(&self, app: &App, _request: HttpRequest) -> Result<Response, ErrorKind> {
        let doc_pages = &app.state::<AppState>().doc_pages_vec();
        let result = app
            .template(
                "docs/index.html",
                Some(json!({
                    "doc_pages": doc_pages,
                    "title": self.seo.0,
                    "description": self.seo.1,
                })),
            )
            .await;

        match result {
            Ok(template) => Ok(Response::html(template)),
            Err(error) => Err(ErrorKind::http(
                StatusCode::INTERNAL_SERVER_ERROR,
                Some(error.to_string()),
            )),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DocPage {
    pub title: &'static str,
    pub description: &'static str,
    pub md_template: &'static str,
    pub route_name: &'static str,
    pub index: u8,
}

#[async_trait]
impl Action for DocPage {
    async fn handle(&self, app: &App, _request: HttpRequest) -> Result<Response, ErrorKind> {
        let doc_pages = &app.state::<AppState>().doc_pages_vec();
        let path = format!("resource/template/docs/md/{}", self.md_template);
        let md = read_to_string(&path);
        let modified: DateTime<Utc> = metadata(path).unwrap().modified().unwrap().into();

        match md {
            Ok(md) => {
                let html = to_html_with_options(
                    md.as_str(),
                    &Options {
                        compile: CompileOptions {
                            allow_dangerous_html: true,
                            ..CompileOptions::default()
                        },
                        ..Options::default()
                    },
                )
                .unwrap();
                let result = app
                    .template(
                        "docs/show.html",
                        Some(json!({
                            "doc_pages": doc_pages,
                            "content": html,
                            "last_updated": modified
                        })),
                    )
                    .await;

                match result {
                    Ok(rendered) => Ok(Response::html(rendered)),
                    Err(error) => Err(ErrorKind::http(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        Some(error.to_string()),
                    )),
                }
            }
            Err(error) => Err(ErrorKind::http(
                StatusCode::NOT_FOUND,
                Some(error.to_string()),
            )),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Seo(pub &'static str, pub &'static str);
