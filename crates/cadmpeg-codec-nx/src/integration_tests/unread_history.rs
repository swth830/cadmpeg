// SPDX-License-Identifier: Apache-2.0
//! End-to-end contract for a feature history that the decoder does not read.

use cadmpeg_test_support::losses::charged_kind;

use crate::loss::NxLossCode;
use crate::test_support::decode_prt;

const CTC_03: &[u8] =
    include_bytes!("../../../../corpus/nist-pmi/nx/nist_ctc_03_asme1_nx1980_rc.prt");
/// The product name in the record area of the feature history.
const PRODUCT: usize = 624_206;
/// The first bytes of the section of the feature history.
const FRAME: usize = 597_176;

/// The number of features, and of losses for a history that does not read.
fn history(part: Vec<u8>) -> (usize, usize) {
    let result = decode_prt(part);
    let kind = NxLossCode::FeatureHistoryUnread.kind();
    let charged = charged_kind(&result.report().losses, &kind).len();
    (result.ir().design.features.len(), charged)
}

#[test]
fn a_history_that_does_not_read_is_charged() {
    let (features, charged) = history(CTC_03.to_vec());
    assert!(features > 0);
    assert_eq!(charged, 0);

    assert!(CTC_03[PRODUCT..].starts_with(b"NX 1980.1700\0"));
    let mut part = CTC_03.to_vec();
    part[PRODUCT] = b'X';
    assert_eq!(history(part), (0, 1));

    // The frame of the section does not read either.
    assert!(CTC_03[FRAME..].starts_with(&[0xff; 4]));
    let mut part = CTC_03.to_vec();
    part[FRAME] = 0;
    assert_eq!(history(part), (0, 1));
}
