//! This module provides SIMD-accelerated and scalar fallback functions for audio processing.
//!
//! The functions in this module are used to retrieve and mix audio samples.

#[cfg(feature = "profiler")]
use time_graph::instrument;

use rodio::Sample;

/// Retrieves samples from a source based on a playback schedule.
#[inline]
#[cfg_attr(feature = "profiler", instrument)]
pub fn retrieve_samples_scalar<'a>(
    source: &'a [Sample],
    playback_schedule: &[u64],
    queue_index: (usize, usize),
    sample_n: u64,
) -> Vec<Sample> {
    if playback_schedule.len() == 0 || queue_index.0 == queue_index.1 {
        return Vec::new();
    }

    let playback_queue: &[u64] = &playback_schedule[queue_index.0..queue_index.1];
    let mut output = Vec::with_capacity(playback_queue.len());

    if playback_queue.len() == 0 {
        output.push(0.0);

        return output;
    }

    for &timestamp in playback_queue {
        if timestamp > sample_n {
            output.push(0.0);

            continue;
        };

        let index = (sample_n - timestamp) as usize;
        if index >= source.len() {
            output.push(0.0);

            continue;
        }

        if let Some(sample) = source.get(index) {
            output.push(*sample);
        }
    }

    output
}

/// Mixes a slice of samples with an input sample.
#[inline]
#[cfg_attr(feature = "profiler", instrument)]
pub fn mix_samples_scalar(samples: &[Sample], input_sample: Option<Sample>) -> Option<Sample> {
    samples
        .into_iter()
        .fold(input_sample, |accumulator, sample| match accumulator {
            Some(s1) => Some(s1 + sample),
            // If you want to make scheduled playback stop after the input Source ended, return None here
            None => Some(*sample),
        })
}

/// Mixes a slice of samples with an input sample.
#[inline]
#[cfg_attr(feature = "profiler", instrument)]
pub fn mix_samples(samples: &[Sample], input_sample: Option<Sample>) -> Option<Sample> {
    mix_samples_scalar(samples, input_sample).map(|s: Sample| s.clamp(-1.0, 1.0))
}

/// Retrieves and mixes samples from a source.
#[inline]
#[cfg_attr(feature = "profiler", instrument)]
pub fn retrieve_and_mix_samples(
    source: &[Sample],
    playback_schedule: &[u64],
    queue_index: (usize, usize),
    sample_n: u64,
) -> Option<Sample> {
    let playing_samples = retrieve_samples_scalar(source, playback_schedule, queue_index, sample_n);

    // Mix scheduled and input samples
    mix_samples_scalar(playing_samples.as_slice(), None)
}
