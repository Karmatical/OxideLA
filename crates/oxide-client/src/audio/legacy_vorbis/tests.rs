use super::*;
#[test]
fn java_pcm_conversion_truncates_and_clips() {
    assert_eq!(pcm16(1.), 32767. / 32768.);
    assert_eq!(pcm16(-1.), -32767. / 32768.);
    assert_eq!(pcm16(2.), 32767. / 32768.);
    assert_eq!(pcm16(-2.), -1.);
    assert_eq!(pcm16(0.5), 16383. / 32768.);
}
