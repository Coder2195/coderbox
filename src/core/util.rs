#[derive(Debug, PartialEq, Clone, Default)]
pub enum LoadingOption<T> {
  #[default]
  None,
  Loading,
  Some(T),
}

#[derive(Debug, PartialEq, Clone, Default)]
pub enum LoadingResult<T, E> {
  #[default]
  Loading,
  Ok(T),
  Err(E),
}

impl<T, E> LoadingResult<T, E> {
  pub fn loading(&self) -> bool {
    match self {
      LoadingResult::Loading => true,
      _ => false,
    }
  }
}

impl<T, E> From<Result<T, E>> for LoadingResult<T, E> {
  fn from(value: Result<T, E>) -> Self {
    match value {
      Result::Ok(t) => LoadingResult::Ok(t),
      Err(e) => LoadingResult::Err(e),
    }
  }
}

impl<T, E> From<T> for LoadingResult<T, E> {
  fn from(value: T) -> Self {
    LoadingResult::Ok(value)
  }
}

impl<T> From<Option<T>> for LoadingOption<T> {
  fn from(value: Option<T>) -> Self {
    match value {
      Some(t) => LoadingOption::Some(t),
      _ => LoadingOption::None,
    }
  }
}

impl<T> From<T> for LoadingOption<T> {
  fn from(value: T) -> Self {
    LoadingOption::Some(value)
  }
}

impl<T> AsRef<LoadingOption<T>> for LoadingOption<T> {
  fn as_ref(&self) -> &LoadingOption<T> {
    self
  }
}

impl<T, E> AsRef<LoadingResult<T, E>> for LoadingResult<T, E> {
  fn as_ref(&self) -> &LoadingResult<T, E> {
    self
  }
}
