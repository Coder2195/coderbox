use std::{fs::File, sync::LazyLock, time::Duration};

use dioxus::signals::GlobalSignal;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player};

pub static SINK: LazyLock<MixerDeviceSink> =
  LazyLock::new(|| DeviceSinkBuilder::open_default_sink().expect("couldn't find sound device"));

pub static PLAYER: LazyLock<Player> = LazyLock::new(|| Player::connect_new(SINK.mixer()));

pub static PAUSED: GlobalSignal<bool> = GlobalSignal::new(|| PLAYER.is_paused());

pub fn pause() {
  PLAYER.pause();
  *PAUSED.write() = PLAYER.is_paused();
}

pub fn play() {
  PLAYER.play();
  *PAUSED.write() = PLAYER.is_paused();
}

pub fn toggle_play() {
  if PLAYER.is_paused() {
    play();
  } else {
    pause();
  }
}

pub static POSITION: GlobalSignal<Duration> = GlobalSignal::new(|| PLAYER.get_pos());
pub static CAN_SEEK: GlobalSignal<bool> = GlobalSignal::new(|| true);

pub fn poll_position() {
  *POSITION.write() = PLAYER.get_pos();
}

pub fn load_sample() {
  let file = File::open("/home/coder2195/music/billiejean.mp3").unwrap();
  let source = Decoder::try_from(file).unwrap();

  PLAYER.append(source);
}

pub fn seek(pos: Duration) {
  if PLAYER.empty() {
    load_sample();
  }
  if PLAYER.try_seek(pos).is_err() {
    *CAN_SEEK.write() = false;
  }
  poll_position();
}
