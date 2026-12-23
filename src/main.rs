use dioxus::{
  desktop::{Config, WindowBuilder},
  prelude::*,
};

#[derive(Debug, Clone, Routable, PartialEq)]
#[rustfmt::skip]
enum Route {
    #[layout(Navbar)]
    #[route("/")]
    Home {},
    #[route("/blog/:id")]
    Blog { id: i32 },
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const MAIN_CSS: Asset = asset!("/assets/main.css");
const HEADER_SVG: Asset = asset!("/assets/header.svg");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
  dioxus::LaunchBuilder::new()
    .with_cfg(
      Config::default().with_menu(None).with_window(
        WindowBuilder::new()
          .with_maximized(true)
          .with_title("Coderbox")
          .with_decorations(true),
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
  }
}

/// Home page
#[component]
fn Home() -> Element {
  rsx! {}
}

/// Blog page
#[component]
pub fn Blog(id: i32) -> Element {
  rsx! {
      div {
          id: "blog",

          // Content
          h1 { "This is blog #{id}!" }
          p { "In blog #{id}, we show how the Dioxus router works and how URL parameters can be passed as props to our route components." }

          // Navigation links
          Link {
              to: Route::Blog { id: id - 1 },
              "Previous"
          }
          span { " <---> " }
          Link {
              to: Route::Blog { id: id + 1 },
              "Next"
          }
      }
  }
}

/// Shared navbar component.
#[component]
fn Navbar() -> Element {
  rsx! {
      div {
          id: "navbar",
          Link {
              to: Route::Home {},
              "Home"
          }
          Link {
              to: Route::Blog { id: 1 },
              "Blog"
          }
      }

      Outlet::<Route> {}
  }
}
