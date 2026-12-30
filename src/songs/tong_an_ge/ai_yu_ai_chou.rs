use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 爱与哀愁 - 童安格 (Angus Tung)
// Source: C Major, 4/4, 74 BPM, no capo (simplified C-major triads)
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, 1992, C-major
pub fn new_tab() -> Tab {
    tab! {
        "7b3a9c52-1e64-4f0b-9a8d-2c5e6f7a8b91"
        Meta: C Major 4 _4 74
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "F" Chord ( 4: 3 5 )
                $duration = _1_2
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "Am,Em" Chord [ ( 6: 3- 5 ) ( 3: 3- 5 ) ] |
                "F,C" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,Am" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                $duration = _1_2
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "Am,Em"
                    "Am;3" Shape ( _ 0 2 2 1 0 )
                    "Em;4" Shape ( 0 2 2 0 0 0 ) |
                "F,C"
                    "F;5" Shape ( 0 2 2 1 0 0 ) +1
                    "C;6" Shape ( _ 3 2 0 1 0 ) |
                "F,G"
                    "F;7" Shape ( 0 2 2 1 0 0 ) +1
                    "G;8" Shape ( 3 2 0 0 0 3 ) |
                "C,Am"
                    "C;9" Shape ( _ 3 2 0 1 0 )
                    "Am;10" Shape ( _ 0 2 2 1 0 ) |
                $duration = _1_8
                "i:1" Pick [ 5 4 3 2 1 2 3 4 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                "v1:1" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v1:2" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v1:3" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v1:4" Word [ "·" "·" "·" "·" _** ] |
                "v1:5" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "v1:6" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v1:7" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "v1:8" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v2:1" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v2:2" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v2:3" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v2:4" Word [ "·" "·" "·" "·" _** ] |
                "v2:5" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "v2:6" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "v2:7" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "v2:8" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "p1:1" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "p1:2" Word [ "·" "·" "·" "·" _** ] |
                "p1:3" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "p1:4" Word [ "·" "·" "·" "·" _** ] |
                "p2:1" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "p2:2" Word [ "·" "·" "·" "·" _** ] |
                "p2:3" Word [ "·" "·" "·" "·" "·" _ _* ] |
                "p2:4" Word [ "·" "·" "·" "·" _** ] |
                "c1:1" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c1:2" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c1:3" Word [ "·" "·" "·" "·" "·" "·" "·" _ ] |
                "c1:4" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c1:5" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c1:6" Word [ "·" "·" "·" "·" "·" "·" "·" _ ] |
                "c1:7" Word [ _*** ] |
                "c2:1" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c2:2" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c2:3" Word [ "·" "·" "·" "·" "·" "·" "·" _ ] |
                "c2:4" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c2:5" Word [ "·" "·" "·" "·" "·" "·" _* ] |
                "c2:6" Word [ "·" "·" "·" "·" "·" "·" "·" _ ] |
                "c2:7" Word [ _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                { chord [ "C" 1 ] guitar [ "C" 1 ; "i:1" | ] }
                { chord [ "Am,Em" | ] guitar [ "Am,Em" | ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] }
            ]}
            {verse Verse [
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ] }
                { chord [ "Am,Em" | ] guitar [ "Am,Em" | ] lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ] }
                { chord [ "C,G" | ] guitar [ "C,G" | ] lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ] }
                { chord [ "Am,Em" | ] guitar [ "Am,Em" | ] lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ] }
                { chord [ "F,C" | ] guitar [ "F,C" | ] lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ] }
            ]}
            {prechorus PreChorus [
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p1:1" | @ 1 ; "p2:1" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "p1:2" | @ 1 ; "p2:2" | @ 2 ] }
                { chord [ "F" 1 ] guitar [ "F" 1 ] lyrics [ "p1:3" | @ 1 ; "p2:3" | @ 2 ] }
                { chord [ "G" 1 ] guitar [ "G" 1 ] lyrics [ "p1:4" | @ 1 ; "p2:4" | @ 2 ] }
            ]}
            {chorus Chorus [
                { chord [ "C,Am" | ] guitar [ "C,Am" | ] lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ] }
                { chord [ "C,Am" | ] guitar [ "C,Am" | ] lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ] }
                { chord [ "Em" 1 ] guitar [ "Em" 1 ] lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ] }
            ]}
            {outro Outro [
                { chord [ "F,G" | ] guitar [ "F,G" | ] }
                { chord [ "C,Am" | ] guitar [ "C,Am" | ] }
                { chord [ "F,G" | ] guitar [ "F,G" | ] }
                { chord [ "C" 1 ] guitar [ "C" 1 ] }
            ]}
        ]
        Form: intro verse prechorus chorus verse prechorus chorus outro
    }
}
