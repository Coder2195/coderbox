use dioxus::prelude::*;

/// Shared navbar component.
#[component]
pub fn Navbar() -> Element {
  rsx! {
      nav {
          id: "navbar",
      }
  }
}
