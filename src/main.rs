mod components;
mod core;
mod pages;
mod testing;

use dioxus::{
  desktop::{
    Config, WindowBuilder, WindowEvent,
    tao::{
      event::{ElementState, Event},
      keyboard::Key::Character,
    },
    use_wry_event_handler,
  },
  prelude::*,
};

use crate::{
  components::ui::{Controls, Navbar},
  core::player::{load_sample, toggle_play},
};
use crate::{
  core::database::setup_database,
  pages::{Home, Lyrics},
};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Layout)]
    #[route("/")]
    Home {},
    #[route("/lyrics")]
    Lyrics {}
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn setup() {
  load_sample();
  setup_database().unwrap()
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
  use_wry_event_handler(move |event, _| {
    if let Event::WindowEvent {
      event: WindowEvent::KeyboardInput {
        event: key_event, ..
      },
      ..
    } = event
    {
      if key_event.logical_key == Character(" ") && key_event.state == ElementState::Released {
        toggle_play();
      }
    }
  });

  rsx! {
    document::Link { rel: "icon", href: FAVICON }
    document::Link { rel: "stylesheet", href: TAILWIND_CSS }
    Router::<Route> {}
  }
}

#[component]
fn Layout() -> Element {
  rsx! {
    Navbar {  }

    div {

      class: "flex-1 overflow-hidden min-h-0",
      Outlet::<Route> {}
    }
    Controls {}
  }
}
