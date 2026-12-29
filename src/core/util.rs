#[derive(Debug, PartialEq, Clone)]
pub enum LoadingOption<T> {
  None,
  Loading,
  Some(T),
}

#[derive(Debug, PartialEq, Clone)]
pub enum LoadingResult<T, E> {
  Loading,
  Ok(T),
  Err(E),
}
