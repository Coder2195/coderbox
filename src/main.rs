mod components;
mod core;
mod pages;

use std::fs::File;

use dioxus::{
  desktop::{Config, WindowBuilder},
  prelude::*,
};
use rodio::Decoder;

use crate::{
  components::layout::{Controls, Navbar},
  core::player::load_sample,
};
use crate::{core::player::PLAYER, pages::Home};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {}
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn setup() {
  load_sample();
}

fn main() {
  setup();

  dioxus::LaunchBuilder::new()
    .with_cfg(
      Config::default().with_window(
        WindowBuilder::new()
          .with_maximized(true)
          .with_title("Coderbox"),
      ),
    )
    .launch(App);
}

#[component]
fn App() -> Element {
  rsx! {
      document::Link { rel: "icon", href: FAVICON }
      document::Link { rel: "stylesheet", href: MAIN_CSS } document::Link { rel: "stylesheet", href: TAILWIND_CSS }
      Router::<Route> {}
      div {
        class: "flex-1",
      }
      Controls {}
  }
}
