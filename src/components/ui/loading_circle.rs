use dioxus::prelude::*;
use icons::{LoaderCircle, LoaderCircleProps};

#[component]
pub fn LoadingCircle(mut props: LoaderCircleProps) -> Element {
  if props.class.is_none() {
    props.class.replace("".into());
  }
  props.class = props.class.map(|c| c + " animate-spin");

  rsx! {
    LoaderCircle {
      ..props
    }
  }
}
