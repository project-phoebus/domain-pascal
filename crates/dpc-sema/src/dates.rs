//! The forms that changed between builds of Apollo's compiler, by the
//! build's own date (`--compiler-date`, YYYYMMDD; bead
//! domain-pascal-lojwl).
//!
//! The date is the one the image names for its compiler ("pas ...
//! 1988/03/31"), not the binary's link date: /sys/alarm/alarm_server,
//! linked 1989-07-20 by a compiler of 1988-04-28, and
//! /sys/drivers/ecat's ecatlib, 1989-04-14 by one of 1988-02-17, have the
//! older forms of their compilers.  Every border was measured by compiling
//! each dated unit of ../source both ways and comparing with its image.
//! Without a date, the latest form.

/// The builds of March 1988 (seen: 1988-03-07 and 1988-03-31): a `tst`
/// repeated after a `for` guard's `subq` or `sub` and after the load of a
/// chain's variable tested against 0.  Not in those of 1986-12-02
/// (/com/em3270 process_escape), 1988-02-01 (/bsd4.3/bin/who `remote`) and
/// 1988-02-17 (ecatlib, ecclib), nor from 1988-04-15 (/etc/rtchk) on.
pub fn march_1988(date: Option<u32>) -> bool {
    date.is_some_and(|d| d > 19880217 && d < 19880415)
}

/// No temporary's place in the frame is taken twice: up to 1988-03-31
/// (1986-12-02 em3270 put, 1988-01-15 swapul filter, 1988-02-17 ecatlib
/// ether2_$send_list, 1988-03-31 siorf, uctnode, /etc/netmain); from
/// 1988-04-15 (systype) on the freed ones are taken again (`dpc-ir`
/// `assign_temps`; bead domain-pascal-ljhs8).
pub fn own_temporaries(date: Option<u32>) -> bool {
    date.is_some_and(|d| d < 19880415)
}

/// Two constants stored in neighbouring elements of a static array make
/// one longword: with it 1988-04-15 (/com/ensubs), without it 1988-12-02
/// (/com/wbak); no build between has a site, the border is assumed.
pub fn merges_elements(date: Option<u32>) -> bool {
    date.is_some_and(|d| d < 19880816)
}

/// A constant set of chars has the char type's 256 bits: up to 1988-06-23
/// (/usr/apollo/bin/las), not from 1988-12-02 on (cpboot, lbr2ar); no
/// build between has a site.
pub fn char_sets_whole(date: Option<u32>) -> bool {
    date.is_some_and(|d| d < 19880811)
}

/// A program's statics of 4 bytes and more start on multiples of 4 or 8:
/// from 1988-03-31 (/etc/netmain get_data) on, not 1987-10-21 (/com/lbr);
/// no build between has a site.
pub fn aligned_statics(date: Option<u32>) -> bool {
    date.map_or(true, |d| d >= 19880331)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each border between the compilers seen on its two sides.
    #[test]
    fn borders_between_the_compilers_seen() {
        for (d, march, whole, aligned) in [
            (19871021, false, true, false),
            (19880217, false, true, false),
            (19880307, true, true, false),
            (19880331, true, true, true),
            (19880415, false, true, true),
            (19880623, false, true, true),
            (19881202, false, false, true),
        ] {
            let d = Some(d);
            assert_eq!(march_1988(d), march, "{d:?}");
            assert_eq!(own_temporaries(d), d < Some(19880415), "{d:?}");
            assert_eq!(char_sets_whole(d), whole, "{d:?}");
            assert_eq!(aligned_statics(d), aligned, "{d:?}");
        }
        assert!(merges_elements(Some(19880415)) && !merges_elements(Some(19881202)));
        assert!(!own_temporaries(None) && !march_1988(None) && !char_sets_whole(None) && !merges_elements(None));
        assert!(aligned_statics(None));
    }
}
