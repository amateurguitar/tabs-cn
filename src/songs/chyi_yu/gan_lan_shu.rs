use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 橄榄树 (Olive Tree) - 齐豫 (Chyi Yu)
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Chinese/橄榄树.md (木吉他弹唱100之39, 1=bA Capo 1 G调)
// Lang: CN
// Status: playtest
// Tags: folk, classic, taiwan
// Tier 1: Merged Songbook (Verse x2 + Bridge + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "e45f9a18-2c7b-4d03-8e91-7b3c6f2a1d04"
        Meta: G Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "A" Chord ( 2: 3 5 )
                "D" Chord ( 5: 3 5 )
                "Am" Chord ( 2: 3- 5 )
                $duration = _1_2
                "Em,A" Chord [ ( 6: 3- 5 ) ( 2: 3 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "A,C" Chord [ ( 2: 3 5 ) ( 4: 3 5 ) ] |
                "Bm,Em" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "D,Em" Chord [ ( 5: 3 5 ) ( 6: 3- 5 ) ] |
                "A,Em" Chord [ ( 2: 3 5 ) ( 6: 3- 5 ) ] |
                "Em,Am" Chord [ ( 6: 3- 5 ) ( 2: 3- 5 ) ] |
                "C,Bm" Chord [ ( 4: 3 5 ) ( 3: 3- 5 ) ] |
                "D,C" Chord [ ( 5: 3 5 ) ( 4: 3 5 ) ] |
                "Bm,C" Chord [ ( 3: 3- 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 1
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "A" Shape ( _ 0 2 2 2 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_2
                "Em,A"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "A;1" Shape ( _ 0 2 2 2 0 ) |
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "A,C"
                    "A;2" Shape ( _ 0 2 2 2 0 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                "Bm,Em"
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2
                    "Em;2" Shape ( 0 2 2 0 0 0 ) |
                "D,Em"
                    "D;1" Shape ( _ _ 0 2 3 2 )
                    "Em;3" Shape ( 0 2 2 0 0 0 ) |
                "A,Em"
                    "A;3" Shape ( _ 0 2 2 2 0 )
                    "Em;4" Shape ( 0 2 2 0 0 0 ) |
                "Em,Am"
                    "Em;5" Shape ( 0 2 2 0 0 0 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "C,Bm"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "Bm;2" Shape ( _ 0 2 2 1 0 ) +2 |
                "D,C"
                    "D;2" Shape ( _ _ 0 2 3 2 )
                    "C;4" Shape ( _ 3 2 0 1 0 ) |
                "Bm,C"
                    "Bm;3" Shape ( _ 0 2 2 1 0 ) +2
                    "C;5" Shape ( _ 3 2 0 1 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ "不" "要" "问" "我" "从" "哪" "里"* ] |
                "v1:2" Word [ "来"**+ _* ] |
                "v1:3" Word [ "我" "的" "故" "乡" "在"* "远"* ] |
                "v1:4" Word [ "方"** _** ] |
                "v1:5" Word [ "为" "什" "么"* "流"** ] |
                "v1:6" Word [ "浪"**+ _* ] |
                "v1:7" Word [ "流"* "浪"* "远"** ] |
                "v1:8" Word [ "方"* "流"* "浪"** ] |

                // Verse 2
                "v2:1" Word [ "为" "了" "天" "空" "飞" "翔" "的"* ] |
                "v2:2" Word [ "小"* "鸟"* _** ] |
                "v2:3" Word [ "为" "了" "山" "间" "轻" "流" "的"* ] |
                "v2:4" Word [ "小"* "溪"* _** ] |
                "v2:5" Word [ "为" "了"* "宽"* "阔" "的"* ] |
                "v2:6" Word [ "草"* "原"* _** ] |
                "v2:7" Word [ "流"* "浪"* "远"** ] |
                "v2:8" Word [ "方"* "流"* "浪"** ] |

                // Bridge
                "b:1" Word [ "还"* "有"* "还"* "有"* ] |
                "b:2" Word [ "为" "了" "梦"* "中"* "的"* ] |
                "b:3" Word [ "橄"* "榄"* "树"** ] |
                "b:4" Word [ "橄"* "榄"* "树"** ] |

                // Outro / Reprise
                "o:1" Word [ "不" "要" "问" "我" "从" "哪" "里"* ] |
                "o:2" Word [ "来"**+ _* ] |
                "o:3" Word [ "我" "的" "故" "乡" "在"* "远"* ] |
                "o:4" Word [ "方"** _** ] |
                "o:5" Word [ "为" "什" "么"* "流"** ] |
                "o:6" Word [ "为" "什" "么"* "流" "浪" "远"* ] |
                "o:7" Word [ "方"** _** ] |
                "o:8" Word [ "为" "了" "我" "梦" "中" "的" "橄"* ] |
                "o:9" Word [ "榄"* "树"**+ ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "Em,A" | ]
                    guitar [ "Em,A" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Em,A" | ]
                    guitar [ "Em,A" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "Em,A" | ]
                    guitar [ "Em,A" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "A,C" | ]
                    guitar [ "A,C" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "A,Em" | ]
                    guitar [ "A,Em" | ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "b:4" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "A,Em" | ]
                    guitar [ "A,Em" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C,Bm" | ]
                    guitar [ "C,Bm" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "D,C" | ]
                    guitar [ "D,C" | ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "o:6" | ]
                } {
                    chord [ "Bm,C" | ]
                    guitar [ "Bm,C" | ]
                    lyrics [ "o:7" | ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "o:8" | ]
                } {
                    chord [ "C,Bm" | ]
                    guitar [ "C,Bm" | ]
                    lyrics [ "o:9" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                }
            ]}
        ]
        Form: verse verse bridge outro
    }
}
