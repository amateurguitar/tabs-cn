use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 雾之恋 (Wu Zhi Lian) - 谭咏麟 (Alan Tam)
// Source: Guitar-Books-07.pdf pp.69-71 (book pp.8-10, 1=C, Capo 0, 4/4)
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, classic, alan-tam
// Tier 2: Photo-Books Songbook (C-shape Capo 0 + 7-bar Intro TAB + 8-bar Outro TAB + exact barlines & 3 voltas)
pub fn new_tab() -> Tab {
    tab! {
        "17bbf20a-a05a-4eab-aefe-fe89aa54be1a"
        Meta: C Major 4 _4 70
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "E" Chord ( 3: 3 5 )
                "Em" Chord ( 3: 3- 5 )
                "Am" Chord ( 6: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                $duration = _1_2
                "F,Em" Chord [ ( 4: 3 5 ) ( 3: 3- 5 ) ] |
                "Dm,G7" Chord [ ( 2: 3- 5 ) ( 5: 3 5 7- ) ] |
                "Dm,D7" Chord [ ( 2: 3- 5 ) ( 2: 3 5 7- ) ] |
                "C,G7" Chord [ ( 1: 3 5 ) ( 5: 3 5 7- ) ] |
                "F,G7" Chord [ ( 4: 3 5 ) ( 5: 3 5 7- ) ] |
                "C,C7" Chord [ ( 1: 3 5 ) ( 1: 3 5 7- ) ] |
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "G,Am" Chord [ ( 5: 3 5 ) ( 6: 3- 5 ) ] |
                "Dm7,D7" Chord [ ( 2: 3- 5 7- ) ( 2: 3 5 7- ) ] |
                "F,A" Chord [ ( 4: 3 5 ) ( 6: 3 5 ) ] |
                "A7,Dm,F"
                    $duration = _1_2
                    "A7;1" Chord ( 6: 3 5 7- )
                    $duration = _1_4
                    "Dm;1" Chord ( 2: 3- 5 )
                    "F;1" Chord ( 4: 3 5 ) |
                "C,Em,Am"
                    $duration = _1_4
                    "C;1" Chord ( 1: 3 5 )
                    "Em;1" Chord ( 3: 3- 5 )
                    $duration = _1_2
                    "Am;1" Chord ( 6: 3- 5 ) |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "E" Shape ( 0 2 2 1 0 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "F,Em"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Dm,G7"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "Dm,D7"
                    "Dm;2" Shape ( _ _ 0 2 3 1 )
                    "D7;1" Shape ( _ _ 0 2 1 2 ) |
                "C,G7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G7;2" Shape ( 3 2 0 0 0 1 ) |
                "F,G7"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "G7;3" Shape ( 3 2 0 0 0 1 ) |
                "C,C7"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "C7;1" Shape ( _ 3 2 3 1 0 ) |
                "F,G"
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "G,Am"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "Dm7,D7"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "D7;2" Shape ( _ _ 0 2 1 2 ) |
                "F,A"
                    "F;4" Shape ( 0 2 2 1 0 0 ) +1
                    "A;1" Shape ( _ 0 2 2 2 0 ) |
                "A7,Dm,F"
                    $duration = _1_2
                    "A7;1" Shape ( _ 0 2 0 2 0 )
                    $duration = _1_4
                    "Dm;3" Shape ( _ _ 0 2 3 1 )
                    "F;5" Shape ( 0 2 2 1 0 0 ) +1 |
                "C,Em,Am"
                    $duration = _1_4
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "Em;2" Shape ( 0 2 2 0 0 0 )
                    $duration = _1_2
                    "Am;2" Shape ( _ 0 2 2 1 0 ) |

                // 7-bar Intro TAB (p.69)
                $duration = _1_16
                "i:1" Pick [ (5 1 **) 2@3* 1@0* _ 2@4 1@0 1@1 1@0 2@3 2@1* ] |
                "i:2" Pick [ (6 3 **) 2@1* 1@1* _* 1@0* 1@1 1@3 1@4* ] |
                "i:3" Pick [ (5 1@3 **) 2@1* 1@1* _ 2@4 1@0 1@1 1@0 2@3 2@1* ] |
                "i:4" Pick [ (6 3 **) 2@1* 1@1* _* 1@0* 1@1 1@4 1@5* ] |
                "i:5" Pick [ (4@3 2@1 ***) _* 3@2* 2@1* 1@0* ] |
                "i:6" Pick [ (5 4 3 2 1 ***) (4 3 2 1 **) (4 3 2 1 **) ] |
                "i:7" Pick [ 5* 4* 3* 2* 1* 2* 3* 2* ] |

                // 8-bar Outro / Interlude TAB (p.71)
                "o:1" Pick [ (5 2 **+) 2@0 2@1 2@3** 1@0** ] |
                "o:2" Pick [ (5 2 **+) 2@0 2@1 2@3** 1@0** ] |
                "o:3" Pick [ (4 2 **+) 2@0 2@1 (5 2@2 **) 2@3** ] |
                "o:4" Pick [ 2@3* 2@0* 3@2* 2@0* 2@1* 1@0* 2@3* 2@1* ] |
                "o:5" Pick [ (5 1@3 **+) 2@1 2@0 2@1**+ 2@0 2@1 ] |
                "o:6" Pick [ (5 1@3 **+) 2@1 2@0 2@1*** ] |
                "o:7" Pick [ (6 1@0 *) 1@3* 1@1* 1@0* 2@3**+ 2@1 2@3 ] |
                "o:8" Pick [ (5 4 3 2 1 ***) (5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse (3 passes: 1. / 2. / 3. voltas)
                "v1:1" Word [ _* "天" "边" "一" "颗" _* "小" "星" "星"** _* ] |
                "v2:1" Word [ _* "海" "边" "一" "颗" _* "小" "星" "星"** _* ] |
                "v3:1" Word [ _* "你" "会" "说" "你" _* "你" "爱" "我"** _* ] |
                "v1:2" Word [ _* "海" "边" "一" "颗" _* "小" "星" "星"** _* ] |
                "v2:2" Word [ _* "天" "边" "一" "颗" _* "小" "星" "星"** _* ] |
                "v3:2" Word [ _* "永" "远" "永" "远" _* "爱" "着" "我"** _* ] |
                "v1:3" Word [ _* "时" "隐" "时" "现" _** _* "闪" "烁" _* ] |
                "v2:3" Word [ _* "默" "默" "静" "着" _** _* "闪" "烁" _* ] |
                "v3:3" Word [ _* "默" "默" "流" "着" _* "泪" "永" "不"* _** ] |
                "v1:4" Word [ "不"* "停"**+ _*** ] |
                "v3:4" Word [ "改"* "变"**+ _*** ] |
                "v1:5" Word [ _ "似" "要"* "悄" "悄" "告" "诉" "这" "世" "界"* _** ] |
                "v2:5" Word [ _ "似" "要"* "暗" "暗" "告" "诉" "我" "与" "你"* _** ] |
                "v3:5" Word [ _* "只"* "怕"* "我"* "要"* "说"* "再"* "见"* ] |
                "v1:6" Word [ "现"* "实"* "实"* "在"* "象" "梦" "幻"* _** ] |
                "v2:6" Word [ "爱"* "意"* "也"* "会"* "象" "梦" "幻"* _** ] |
                "v3:6" Word [ "我"* "怕"* "终"* "于"* "有" "一" "天"* _** ] |
                // Volta 1
                "v1:7" Word [ _ "你" "要" "看"**+ _* "始" "终" "看" "不"* ] |
                "v1:8" Word [ "清"*** _*** ] |
                // Volta 2
                "v2:7" Word [ _** "转" "眼" "间"* _** "会"* "失"* ] |
                "v2:8" Word [ "去"*** _*** ] |
                // Volta 3 -> Bridge
                "v3:7" Word [ _* "再" "也" "不"* _* "不" "会" "再"* "想"** ] |
                "v3:8" Word [ "你"*** _* "如"* "雾"** ] |

                // Bridge (4 bars)
                "b:1" Word [ "起"**+ "暗" "暗" "遮"* "掩"* "身"* "边"* ] |
                "b:2" Word [ "你"*** _** "象"* "雾"* ] |
                "b:3" Word [ "里"**+ "变"* "幻"* "化"* "不"* "定"* ] |
                "b:4" Word [ "无"*** _* "法"* _** ] |

                // Chorus (12 vocal bars, repeated 2x)
                "c:1"  Word [ "记"**+ "以" "往" "那"* "刻"* _ "你" "怎"* ] |
                "c:2"  Word [ "闯"* "进"* "我"* "心"* "里"**+ "曾" "经" ] |
                "c:3"  Word [ "爱" "着" "你"* _* "还" "是" "爱" "着" "你"* _* "你"* ] |
                "c:4"  Word [ "永"* "在"* "我"* "心"* _*** ] |
                "c:5"  Word [ "每" "次" "我"* "望" "着" "你"* _*** ] |
                "c:6"  Word [ "每" "次" "我"* "望" "着" "你"* _*** ] |
                "c:7"  Word [ "你"* "那"* "眼" "光"*+ "中"* "也"* "都"* "带"* ] |
                "c:8"  Word [ "泪"*** _*** ] |
                "c:9"  Word [ "每" "次" "我"* "望" "着" "你"* _*** ] |
                "c:10" Word [ "每" "次" "我"* "望" "着" "你"* _*** ] |
                "c:11" Word [ "你"* "那"* "眼"* "中"* "都"**+ "有"* ] |
                "c:12" Word [ "我"*** _*** ] |
                // Interlude bar 8 pickup -> Chorus pass 2
                "i:pickup" Word [ _*** _* "无"* "法"** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ; "i:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:3" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ; "i:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:5" | ]
                } {
                    chord [ "A7,Dm,F" | ]
                    guitar [ "A7,Dm,F" | ; "i:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:7" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ; "v3:1" | @ 3 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ; "v3:2" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ; "v3:3" | @ 3 ]
                } {
                    chord [ "F,Em" | ]
                    guitar [ "F,Em" | ]
                    lyrics [ "v1:4" | @ 1 2 ; "v3:4" | @ 3 ]
                } {
                    chord [ "Dm,G7" | ]
                    guitar [ "Dm,G7" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ; "v3:5" | @ 3 ]
                } {
                    chord [ "C,Em,Am" | ]
                    guitar [ "C,Em,Am" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ; "v3:6" | @ 3 ]
                } {
                    chord [ "Dm,D7" | @ 1 ; "Dm,G7" | @ 2 3 ]
                    guitar [ "Dm,D7" | @ 1 ; "Dm,G7" | @ 2 3 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ; "v3:7" | @ 3 ]
                } {
                    chord [ "G" 1 @ 1 ; "C" 1 @ 2 ; "C,G7" | @ 3 ]
                    guitar [ "G" 1 @ 1 ; "C" 1 @ 2 ; "C,G7" | @ 3 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ; "v3:8" | @ 3 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "F,G7" | ]
                    guitar [ "F,G7" | ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "C,C7" | ]
                    guitar [ "C,C7" | ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "C,C7" | ]
                    guitar [ "C,C7" | ]
                    lyrics [ "b:4" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "F,Em" | ]
                    guitar [ "F,Em" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "G,Am" | ]
                    guitar [ "G,Am" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Dm7,D7" | ]
                    guitar [ "Dm7,D7" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "F,G7" | ]
                    guitar [ "F,G7" | ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:12" | ]
                }
            ]}
            {outro Interlude [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "o:2" | ]
                } {
                    chord [ "F,A" | ]
                    guitar [ "F,A" | ; "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "o:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "o:7" | ]
                } {
                    chord [ "C,C7" | @ 1 ; "C" 1 @ 2 ]
                    guitar [ "C,C7" | @ 1 ; "C" 1 @ 2 ; "o:8" | @ 2 ]
                    lyrics [ "i:pickup" | @ 1 ]
                }
            ]}
        ]
        Form: intro verse verse verse bridge chorus outro chorus outro
    }
}
