use axum::{
  extract::Form,
  response::{Html, IntoResponse},
};
use maud::{PreEscaped, html};
use serde::Deserialize;

use crate::{
  ctx::ResponseSeed, markdown::Markdown, page_wrapper::page_wrapper,
};

const TEXTAREA_CLASS: &str = concat!(
  "w-full resize-y font-mono text-sm p-3 rounded-sm ",
  "border border-light-fg-dimmer/50 dark:border-dark-fg-dimmer/50 ",
  "bg-light-bg-2 dark:bg-dark-bg-2 ",
  "focus:outline-none focus:border-light-accent dark:focus:border-dark-accent",
);

const PLACEHOLDER: &str = "# Paste some markdown.";

pub(crate) async fn playground_page(
  ResponseSeed(ctx, resp): ResponseSeed,
) -> impl IntoResponse {
  const TITLE: &str = "Markdown Playground";

  let page = html! {
    p class="text-light-fg-dim dark:text-dark-fg-dim" {
      "Paste or type markdown below to see it rendered live."
    }
    p class="text-light-fg-dim dark:text-dark-fg-dim" {
      "I created this because I put a lot of energy into tuning the way this \
      blog renders markdown, and thus it is now my favorite markdown renderer."
    }

    form method="post" action="/playground/view" target="_blank" {
      textarea
        name="content"
        rows="5"
        spellcheck="false"
        placeholder=(PLACEHOLDER)
        class=(TEXTAREA_CLASS)
        hx-post="/playground/render"
        hx-trigger="input changed delay:100ms"
        hx-target="#preview"
        hx-swap="innerHTML" { }

      button type="submit" class="mt-2 rounded text-sm px-3 py-2 font-bold dark:bg-dark-accent dark:text-dark-bg-1 cursor-pointer" { "Open in a new page" }
    }

    hr;

    div id="preview" class="markdown" { }
  };

  let doc = page_wrapper(TITLE, page, ctx);
  resp.into_stream(doc)
}

#[derive(Deserialize)]
pub(crate) struct RenderInput {
  content: String,
}

pub(crate) async fn render(
  Form(input): Form<RenderInput>,
) -> impl IntoResponse {
  Html(Markdown::new(&input.content).render_to_html())
}

pub(crate) async fn view(
  ResponseSeed(ctx, resp): ResponseSeed,
  Form(input): Form<RenderInput>,
) -> impl IntoResponse {
  let page = maud::html! {
    div class="markdown" {
      (PreEscaped(Markdown::new(&input.content).render_to_html()))
    }
  };

  resp.into_stream(page_wrapper("Markdown Playground", page, ctx))
}
