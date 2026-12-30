use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 童话 (Fairy Tale) - 光良 (Guang Liang)
// Source: 半音符 C调弹唱吉他谱 (1=F, Capo 5, 4/4) — 52cmajor.com/tab/72415682514288641
// Lang: CN
// Status: playtest
// Tags: mandopop, ballad, guang-liang
// Tier 2: Accurate Engraved Songbook (C-shape Capo 5 + Intro TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "1489683c-a62b-44a6-b5e4-b198e4de0977"
        Meta: C Major 4 _4 68
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Am7" Chord ( 6: 3- 5 7- )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "E" Chord ( 3: 3 5 )
                $duration = _1_2
                "F,Dm7" Chord [ ( 4: 3 5 ) ( 2: 3- 5 7- ) ] |
                "C,E" Chord [ ( 1: 3 5 ) ( 3: 3 5 ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "C,C7" Chord [ ( 1: 3 5 ) ( 1: 3 5 7- ) ] |
                $duration = _1_4
                "C,E,Am" Chord [ ( 1: 3 5 ) ( 3: 3 5 ) ( 6: 3- 5 * ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 5
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Am7" Shape ( _ 0 2 0 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "E" Shape ( 0 2 2 1 0 0 )
                $duration = _1_2
                "F,Dm7"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "Dm7;1" Shape ( _ _ 0 2 1 1 ) |
                "C,E"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "E;1" Shape ( 0 2 2 1 0 0 ) |
                "F,G"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "C,C7"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "C7;1" Shape ( _ 3 2 3 1 0 ) |
                $duration = _1_4
                "C,E,Am"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "E;2" Shape ( 0 2 2 1 0 0 )
                    $duration = _1_2
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                $duration = _1_8
                "i:1" Pick [ (5 1) 4 3 2 2 3 1@0 2@3 ] |
                "i:2" Pick [ (5 2@3) 4 3 2 2 2@1 2@0 3 ] |
                "i:3" Pick [ (6 2@0) 4 3 2 2 3 1@5 1@3 ] |
                "i:4" Pick [ (6 1) 4 3 2 _** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 4 pickup -> Verse
                "i:4" Word [ _** _ "忘" "了" "有" ] |

                // Verse (7 bars)
                "v:1" Word [ "多"* "久"* _ "再" "没" "听" ] |
                "v:2" Word [ "到"* "你"* _ "对" "我" "说" ] |
                "v:3" Word [ "你"* _ "最" "爱" "的" "故"* ] |
                "v:4" Word [ "事"** _ "我" "想" "了" ] |
                "v:5" Word [ "很"* "久"* _ "我" "开" "始" ] |
                "v:6" Word [ "慌"* "了"* _ "是" "不" "是" ] |
                "v:7" Word [ "我" "又" "做" "错" "了" "什" "么"* ] |

                // Pre-Chorus (9 bars, repeated with Chorus)
                "pc:1" Word [ _** _ "你" "哭" "着" ] |
                "pc:2" Word [ "对" "我" "说"* _ "童" "话" "里" ] |
                "pc:3" Word [ "都" "是" "骗" "人" "的" "我" "不" "可" ] |
                "pc:4" Word [ "能"* _ "是" "你" "的" "王" "子" ] |
                "pc:5" Word [ _** _ "也" "许" "你" ] |
                "pc:6" Word [ "不" "会" "懂"* _ "从" "你" "说" ] |
                "pc:7" Word [ "爱" "我" "以" "后"* "我" "的" "天" ] |
                "pc:8" Word [ "空"* _ "星" "星" "都" "亮" "了" ] |
                "pc:9" Word [ _** _ "我" "愿" "变" ] |

                // Chorus (10 bars)
                "c:1" Word [ "成"* "童" "话" "里"* "你" "爱" ] |
                "c:2" Word [ "的" "那" "个" "天" "使" "张" "开" "双" ] |
                "c:3" Word [ "手"* "变" "成" "翅" "膀" "守" "护" ] |
                "c:4" Word [ "你"** _ "你" "要" "相" ] |
                "c:5" Word [ "信"* "相" "信" "我" "们" "会" "像" ] |
                "c:6" Word [ "童" "话" "故" "事" "里"* "幸" "福" ] |
                "c:7" Word [ "和"* "快" "乐" "是"* "结"* ] |
                "c:8" Word [ "局"**+ "一" "起" ] |
                "c:9" Word [ "写"* "我" "们" "的"* "结"* ] |
                "c:10" Word [ "局"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ; "i:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:4" | ]
                    lyrics [ "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "F,Dm7" | ]
                    guitar [ "F,Dm7" | ]
                    lyrics [ "v:7" | ]
                }
            ]}
            {prechorus PreChorus [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:1" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "pc:2" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "pc:3" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "pc:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:5" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "pc:6" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "pc:7" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "pc:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:9" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,E" | ]
                    guitar [ "C,E" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "C,C7" | ]
                    guitar [ "C,C7" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "C,E,Am" | ]
                    guitar [ "C,E,Am" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:10" | ]
                }
            ]}
        ]
        Form: intro verse prechorus chorus prechorus chorus
    }
}
