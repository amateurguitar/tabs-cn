use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 外面的世界 (The Outside World) - 齐秦 (Chyi Chin)
// Source: Guitar-Books-07.pdf pp.80-82 (Book pp.35-37, 1=G 4/4)
// Lang: CN
// Status: playtest
// Tags: classic, folk, taiwan, photo-books
// Tier 2: Merged Songbook (Intro TAB + Verse x2 + Chorus x2 + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "9a4c2f71-8d1e-4b35-a602-5f8d3c1e7b49"
        Meta: G Major 4 _4 76
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "G" Chord ( 1: 3 5 )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,D7" Chord [ ( 4: 3 5 ) ( 5: 3 5 7- ) ] |
                "G,Em" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
                "Am7,A7" Chord [ ( 2: 3- 5 7- ) ( 2: 3 5 7- ) ] |
                "D7,D11" Chord [ ( 5: 3 5 7- ) ( 5: 4 5 7- ) ] |
                $duration = _1_4
                "G,D,Em" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ( 6: 3- 5 *) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "C,D7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D7;1" Shape ( _ _ 0 2 1 2 ) |
                "G,Em"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Am7,A7"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "A7;1" Shape ( _ 0 2 0 2 0 ) |
                "D7,D11"
                    "D7;2" Shape ( _ _ 0 2 1 2 )
                    "D11;1" Shape ( _ 0 0 2 1 3 ) |
                $duration = _1_4
                "G,D,Em"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "D;2" Shape ( _ _ 0 2 3 2 )
                    "Em;2" Shape ( 0 2 2 0 0 0 ) * |
                $duration = _1_8
                // Opening fingerpicking pattern from p.80 top line
                "i:1" Pick [ (6 1) 3 2 1 (4 1) 3 2 1 ] |
                "i:2" Pick [ (6 1) 3 2 3 (6 1) 3 4@0 4@2 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse (repeated x2 with identical lyrics on both passes)
                "v:1" Word [ _ "在" "很" "久" "很" "久" "以"* ] |
                "v:2" Word [ "前"** "你" "拥" "有" "我" ] |
                "v:3" Word [ _ "我" "拥" "有" "你"** ] |
                "v:4" Word [ _*** ] |
                "v:5" Word [ _ "在" "很" "久" "很" "久" "以"* ] |
                "v:6" Word [ "前"** "你" "离" "开" "我" ] |
                "v:7" Word [ "去" "远" "空" "翱" "翔"** ] |
                "v:8" Word [ _*** ] |

                // Chorus (Pass 1 & Pass 2 — varies on bars 6-7!)
                "c:1" Word [ _ "外" "面" "的" "世" "界" "很" "精" ] |
                "c:2" Word [ "彩"*** ] |
                "c:3" Word [ _ "外" "面" "的" "世" "界" "很" "无" ] |
                "c:4" Word [ "奈"*** ] |
                "c:5" Word [ "当" "你" "觉" "得" "外" "面" "的" "世" ] |
                "c1:6" Word [ "界" "很" "精" "彩"** "我" ] |
                "c2:6" Word [ "界" "很" "无" "奈"** "我" ] |
                "c1:7" Word [ "会" "在" "这" "里" "衷" "心" "祝" "福" ] |
                "c2:7" Word [ "还" "在" "这" "里" "耐" "心" "等" "着" ] |
                "c:8" Word [ "你"*** ] |

                // Tag / Refrain (p.81 bottom -> p.82)
                "c:9" Word [ "每" "当" "夕" "阳" "西" "沉" "的" "时" ] |
                "c:10" Word [ "候"** _ "我" "总" "是" ] |
                "c:11" Word [ _ "在" "这" "里" "盼" "望" "你"* ] |
                "c:12" Word [ _*** ] |
                "c:13" Word [ _ "天" "空" "中" "虽" "然" "飘" "着" ] |
                "c:14" Word [ "雨"** _* "我" "依" ] |
                "c:15" Word [ "然" "等" "待" "你" "的" "归"* _ ] |
                "c:16" Word [ "期"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ; "i:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:2" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                } {
                    chord [ "G,D,Em" | ]
                    guitar [ "G,D,Em" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "v:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:4" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "v:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:8" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                } {
                    chord [ "Am7,A7" | ]
                    guitar [ "Am7,A7" | ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ]
                } {
                    chord [ "D7,D11" | ]
                    guitar [ "D7,D11" | ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:16" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
