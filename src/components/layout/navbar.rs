use dioxus::prelude::*;

use crate::Route;

/// Shared navbar component.
#[component]
pub fn Navbar() -> Element {
  rsx! {
      nav {
          id: "navbar",

      }

      Outlet::<Route> {}
  }
}
