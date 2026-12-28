use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 十年 (Ten Years) - 陈奕迅 (Eason Chen)
// Source: Guitar-Books-08.pdf pp.1-2 (吉他爱好者, 原调 1=bA, 选调 1=G, Capo 1, 64 BPM)
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, eason, photo-books
// Tier 2: Merged Songbook (Intro TAB + Verse + Pre-Chorus + Chorus + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "6b3d8f12-4a9c-4e70-b815-2c7e9a4d0f63"
        Meta: G Major 4 _4 64
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em9" Chord ( 6: 3- 5 7- )
                "Em" Chord ( 6: 3- 5 )
                "G" Chord ( 1: 3 5 )
                $duration = _1_2
                "D,Em" Chord [ ( 5: 3 5 ) ( 6: 3- 5 ) ] |
                "C9,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "Am7,F" Chord [ ( 2: 3- 5 7- ) ( 7b: 3 5 ) ] |
                "C,Cm" Chord [ ( 4: 3 5 ) ( 4: 3- 5 ) ] |
                "B7,Em" Chord [ ( 3: 3 5 7- ) ( 6: 3- 5 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "G,D/#F" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ] |
                "Em,Em/D" Chord [ ( 6: 3- 5 ) ( 6: 3- 5 /7- ) ] |
                $duration = _1_4
                "G,D/#F,Em9" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ( 6: 3- 5 7- *) ] |
                "#Fm7-5,bEm7,D" Chord [ ( 7: 3- 5% 7- ) ( 6b: 3- 5 7- ) ( 5: 3 5 *) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 1
                $duration = _1
                "Em9" Shape ( 0 2 0 0 3 2 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "D,Em"
                    "D;1" Shape ( _ _ 0 2 3 2 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "C9,D"
                    "C9;1" Shape ( _ 3 2 0 3 0 )
                    "D;2" Shape ( _ _ 0 2 3 2 ) |
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;3" Shape ( _ _ 0 2 3 2 ) |
                "C,G"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "Am7,F"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1 |
                "C,Cm"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "Cm;1" Shape ( _ 0 2 2 1 0 ) +3 |
                "B7,Em"
                    "B7;1" Shape ( _ 2 1 2 0 2 )
                    "Em;2" Shape ( 0 2 2 0 0 0 ) |
                "C,D"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "D;4" Shape ( _ _ 0 2 3 2 ) |
                "G,D/#F"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "D/#F;1" Shape ( 2 _ 0 2 3 2 ) |
                "Em,Em/D"
                    "Em;3" Shape ( 0 2 2 0 0 0 )
                    "Em/D;1" Shape ( _ _ 0 0 0 0 ) |
                $duration = _1_4
                "G,D/#F,Em9"
                    "G;4" Shape ( 3 2 0 0 0 3 )
                    "D/#F;2" Shape ( 2 _ 0 2 3 2 )
                    "Em9;1" Shape ( 0 2 0 0 3 2 ) * |
                "#Fm7-5,bEm7,D"
                    "#Fm7-5;1" Shape ( 2 _ 2 2 1 _ )
                    "bEm7;1" Shape ( _ _ 1 3 2 2 )
                    "D;5" Shape ( _ _ 0 2 3 2 ) * |
                $duration = _1_8
                // Signature G -> D/#F -> Em9 descending bass intro TAB (p.1 top line)
                "i:1" Pick [ 6@3 3@0 2@3 6@2 3@2 2@3 6@0 1@2 ] |
                "i:2" Pick [ 4@0 3@2 2@3 4@4 (6 3 2 1 *) (4 3 2 *) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse
                "v:1" Word [ "如" "果" "那" "两" "个" "字" "没" "颤" ] |
                "v:2" Word [ "抖" "我" "不" "会" "发" "现" "难" "受" ] |
                "v:3" Word [ "怎" "么" "说" "出" "口" "也" "不" "过" ] |
                "v:4" Word [ "是" "分" "手"** "如" "果" ] |
                "v:5" Word [ "对" "于" "明" "天" "没" "有" "要" "求" ] |
                "v:6" Word [ "牵" "牵" "手" "就" "像" "旅" "游"* ] |
                "v:7" Word [ "成" "千" "上" "万" "个" "门" "口"* ] |
                "v:8" Word [ "总" "有" "一" "个" "人" "要" "先" "走" ] |

                // Pre-Chorus
                "p:1" Word [ _ "怀" "抱" "既" "然" "不" "能" "逗" ] |
                "p:2" Word [ "留" "何" "不" "在" "离" "开" "时" "候" ] |
                "p:3" Word [ "一" "边" "享" "受"*+ "一" "边" ] |
                "p:4" Word [ "泪" "流"** "十" "年" "之" ] |

                // Chorus
                "c:1" Word [ "前" "我" "不" "认" "识" "你" "不" "属" ] |
                "c:2" Word [ "于" "我" "我" "们" "还" "是" "一" "样" ] |
                "c:3" Word [ "陪" "在" "一" "个" "陌" "生" "人" "左" ] |
                "c:4" Word [ "右" "走" "过" "渐" "渐" "熟" "悉" "街" ] |
                "c:5" Word [ "头"** _ "十" "年" "之" ] |
                "c:6" Word [ "后" "我" "们" "是" "朋" "友" "还" "可" ] |
                "c:7" Word [ "以" "问" "候" "只" "是" "那" "温" "柔" ] |
                "c:8" Word [ "再" "也" "找" "不" "到" "拥" "抱" "理" ] |
                "c:9" Word [ "由" "情" "人" "最" "后" "难" "免" "沦" ] |
                "c:10" Word [ "为" "朋" "友"** _* ] |

                // Outro (p.2 bottom)
                "o:1" Word [ "直" "到" "和" "你" "作" "多" "年" "朋" ] |
                "o:2" Word [ "友" "才" "明" "白" "我" "的" "眼" "泪" ] |
                "o:3" Word [ "不" "是" "为" "你" "流" "也" "为" "别" ] |
                "o:4" Word [ "人" "而" "流"** _* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G,D/#F,Em9" | ]
                    guitar [ "G,D/#F,Em9" | ; "i:1" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ; "i:2" | ]
                } {
                    chord [ "G,D/#F,Em9" | ]
                    guitar [ "G,D/#F,Em9" | ; "i:1" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ; "i:2" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G,D/#F,Em9" | ]
                    guitar [ "G,D/#F,Em9" | ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "C9,D" | ]
                    guitar [ "C9,D" | ]
                    lyrics [ "v:3" | ]
                } {
                    chord [ "Em9" 1 ]
                    guitar [ "Em9" 1 ]
                    lyrics [ "v:4" | ]
                } {
                    chord [ "G,D/#F,Em9" | ]
                    guitar [ "G,D/#F,Em9" | ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "C9,D" | ]
                    guitar [ "C9,D" | ]
                    lyrics [ "v:7" | ]
                } {
                    chord [ "Em9" 1 ]
                    guitar [ "Em9" 1 ]
                    lyrics [ "v:8" | ]
                }
            ]}
            {pre_chorus PreChorus [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "p:1" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "p:2" | ]
                } {
                    chord [ "Am7,F" | ]
                    guitar [ "Am7,F" | ]
                    lyrics [ "p:3" | ]
                } {
                    chord [ "#Fm7-5,bEm7,D" | ]
                    guitar [ "#Fm7-5,bEm7,D" | ]
                    lyrics [ "p:4" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C,Cm" | ]
                    guitar [ "C,Cm" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "B7,Em" | ]
                    guitar [ "B7,Em" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C,Cm" | ]
                    guitar [ "C,Cm" | ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "B7,Em" | ]
                    guitar [ "B7,Em" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c:10" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G,D/#F,Em9" | ]
                    guitar [ "G,D/#F,Em9" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "D,Em" | ]
                    guitar [ "D,Em" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C9,D" | ]
                    guitar [ "C9,D" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G,D/#F" | ]
                    guitar [ "G,D/#F" | ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "Em,Em/D" | ]
                    guitar [ "Em,Em/D" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse pre_chorus chorus pre_chorus chorus outro
    }
}
