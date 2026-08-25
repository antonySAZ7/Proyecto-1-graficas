use rodio::{OutputStream, OutputStreamHandle, Sink, Source, source::SineWave};
use std::time::Duration;

pub struct Audio {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    music: Sink,
}

impl Audio {
    pub fn new() -> Option<Self> {
        let (_stream, handle) = OutputStream::try_default().ok()?;
        let music = Sink::try_new(&handle).ok()?;

        Some(Self {
            _stream,
            handle,
            music,
        })
    }

    pub fn start_background(&self) {
        if !self.music.empty() {
            return;
        }

        let low_note = SineWave::new(55.0)
            .amplify(0.06)
            .take_duration(Duration::from_millis(1200));
        let pulse = SineWave::new(82.0)
            .amplify(0.035)
            .take_duration(Duration::from_millis(1200));

        self.music.append(low_note.mix(pulse).repeat_infinite());
        self.music.play();
    }

    pub fn play_note_sound(&self) {
        self.play_tone(660.0, 120, 0.16);
        self.play_tone(880.0, 90, 0.12);
    }

    pub fn play_success_sound(&self) {
        self.play_tone(392.0, 180, 0.18);
        self.play_tone(523.0, 220, 0.18);
        self.play_tone(659.0, 260, 0.16);
    }

    pub fn play_fail_sound(&self) {
        self.play_tone(140.0, 250, 0.22);
        self.play_tone(90.0, 350, 0.2);
    }

    fn play_tone(&self, frequency: f32, duration_ms: u64, volume: f32) {
        if let Ok(sink) = Sink::try_new(&self.handle) {
            let source = SineWave::new(frequency)
                .take_duration(Duration::from_millis(duration_ms))
                .amplify(volume);

            sink.append(source);
            sink.detach();
        }
    }
}
