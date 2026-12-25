use rodio_scheduler::mixing;

#[test]
fn test_mix_samples_some_input() {
    let samples = vec![0.1f32, 0.2, 0.3];
    let input_sample = Some(-0.05f32);

    let result = mixing::mix_samples(&samples, input_sample);

    assert_eq!(result, Some(0.55f32));
}

#[test]
fn test_mix_samples_none_input() {
    let samples = vec![0.1f32, 0.2, 0.3];
    let input_sample = None;

    let result = mixing::mix_samples(&samples, input_sample);

    assert_eq!(result, Some(0.6f32));
}

#[test]
fn test_mix_empty_samples() {
    let samples: Vec<f32> = vec![];
    let input_sample = Some(0.5f32);

    let result = mixing::mix_samples(&samples, input_sample);

    assert_eq!(result, Some(0.5f32));
}

#[test]
fn test_mix_samples_clamping() {
    let samples = vec![1.0f32, 1.0, 23.0];
    let input_sample = Some(1.0f32);

    let result = mixing::mix_samples(&samples, input_sample);

    assert_eq!(result, Some(1.0f32));
}

#[test]
fn test_retrieve_and_mix_samples_basic() {
    let source = vec![0.1f32, 0.2, 0.3, 0.4, 0.5];
    let playback_schedule = vec![0, 2, 4];
    let queue_index = (0, 3);
    let sample_n = 4;

    let result =
        mixing::retrieve_and_mix_samples(&source, &playback_schedule, queue_index, sample_n);

    // The samples should be [0.5, 0.3, 0.1]
    assert_eq!(result, Some(0.5f32 + 0.3 + 0.1));
}

#[test]
fn test_retrieve_and_mix_samples_none_playing() {
    let source = vec![1.0f32, 0.1, 0.2, -4.0, 0.0];
    let playback_schedule = vec![10, 12, 14];

    // NOTE: This test contains a situation that shouldn't happen
    // (the window provided by queue_index contains samples from the future)
    // Nevertheless, its useful to test for this as we could want to introduce
    // some sort of grouping in the future.
    let queue_index = (0, 3);
    let sample_n = 4;

    let result =
        mixing::retrieve_and_mix_samples(&source, &playback_schedule, queue_index, sample_n);
    assert_eq!(result, Some(0.0f32));
}

#[test]
fn test_retrieve_and_mix_samples_empty_schedule() {
    let source = vec![1.0f32, 0.0, -3.0, 0.2, 0.5];
    let playback_schedule = vec![];
    let queue_index = (0, 0);
    let sample_n = 4;

    let result =
        mixing::retrieve_and_mix_samples(&source, &playback_schedule, queue_index, sample_n);

    // retrieve_and_mix_samples should return None here because if the playback_schedule is empty,
    // then the scheduled source has ended (or never started).
    assert_eq!(result, None);
}

#[test]
fn test_retrieve_and_mix_samples_scalar_out_of_bounds() {
    let source = vec![0.0f32, 0.1, 0.2];
    let playback_schedule = vec![0, 5, 10];

    // NOTE: This test contains a situation that shouldn't happen
    // (the window provided by queue_index contains samples that have already ended)
    // Nevertheless, its useful to test for this as to prevent errors from the
    // SingleSourceScheduler window implementation from trickling down.
    let queue_index = (0, 3);
    let sample_n = 4;

    let result =
        mixing::retrieve_and_mix_samples(&source, &playback_schedule, queue_index, sample_n);

    assert_eq!(result, Some(0.0f32));
}
