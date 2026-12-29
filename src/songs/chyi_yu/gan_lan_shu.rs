use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 橄榄树 (Olive Tree) - 齐豫 (Chyi Yu)
// Source: 17吉他网 D调弹唱六线谱 (编配: 乔野, 1=D, Capo 0, 4/4) — jitaba.net/pu/7251.html
// Lang: CN
// Status: playtest
// Tags: folk, classic, taiwan
// Tier 2: Accurate Engraved Songbook (D Major Capo 0 + 11-bar Intro TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "e45f9a18-2c7b-4d03-8e91-7b3c6f2a1d04"
        Meta: D Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "Bm" Chord ( 6: 3- 5 )
                "E" Chord ( 2: 3 5 )
                "A" Chord ( 5: 3 5 )
                "G" Chord ( 4: 3 5 )
                "#Fm" Chord ( 3: 3- 5 )
                "D" Chord ( 1: 3 5 )
                $duration = _1_2
                "Bm,E" Chord [ ( 6: 3- 5 ) ( 2: 3 5 ) ] |
                "E,Bm" Chord [ ( 2: 3 5 ) ( 6: 3- 5 ) ] |
                "D,Bm" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
                "D,E" Chord [ ( 1: 3 5 ) ( 2: 3 5 ) ] |
                "D,#Fm" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "#Fm,G" Chord [ ( 3: 3- 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "E" Shape ( 0 2 2 1 0 0 )
                "A" Shape ( _ 0 2 2 2 0 )
                "G" Shape ( 0 2 2 1 0 0 ) +3
                "#Fm" Shape ( 0 2 2 0 0 0 ) +2
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "Bm,E"
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2
                    "E;1" Shape ( 0 2 2 1 0 0 ) |
                "E,Bm"
                    "E;2" Shape ( 0 2 2 1 0 0 )
                    "Bm;2" Shape ( _ 0 2 2 1 0 ) +2 |
                "D,Bm"
                    "D;1" Shape ( _ _ 0 2 3 2 )
                    "Bm;3" Shape ( _ 0 2 2 1 0 ) +2 |
                "D,E"
                    "D;2" Shape ( _ _ 0 2 3 2 )
                    "E;3" Shape ( 0 2 2 1 0 0 ) |
                "D,#Fm"
                    "D;3" Shape ( _ _ 0 2 3 2 )
                    "#Fm;1" Shape ( 0 2 2 0 0 0 ) +2 |
                "#Fm,G"
                    "#Fm;2" Shape ( 0 2 2 0 0 0 ) +2
                    "G;1" Shape ( 0 2 2 1 0 0 ) +3 |
                $duration = _1_8
                // Signature 11-bar Intro TAB (D Major / B Dorian, 17吉他网 p.1)
                "i:1" Pick [ 4 3 2 4 1 4 3 1 ] |
                "i:2" Pick [ 4 3 2 4 1 4 3 1 ] |
                "i:3" Pick [ 1 4 2 1@0 1 4 3 1 ] |
                "i:4" Pick [ 1 4 2 1@0 1 4 1@4 1 ] |
                "i:5" Pick [ 1 4 2 2@3 1 4 3 2 ] |
                "i:6" Pick [ 1 4 2 2@3 1 4 2@3 2 ] |
                "i:7" Pick [ 2 4 3 4* 3 2 4 ] |
                "i:8" Pick [ 2 4 3 4* 3 2 4 ] |
                "i:9" Pick [ 4 5 4 3 4 3 1 5 ] |
                "i:10" Pick [ 5 4 3 1 4 3 4 1 ] |
                "i:11" Pick [ 5 4 3 1 4 3 4 1 ] |
                "o:end" Pick [ (5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 11 pickup -> Verse 1
                "i:11" Word [ _**+ "不" "要" ] |

                // Verse 1 & Verse 3 (Reprise 2) — identical melody & bars 1-13
                "v1:1" Word [ "问"* "我"* "从"* "哪" "里" ] |
                "v1:2" Word [ "来"*** ] |
                "v1:3" Word [ _**+ "我" "的" ] |
                "v1:4" Word [ "故"* "乡"* "在"* "远"* ] |
                "v1:5" Word [ "方"*** ] |
                "v1:6" Word [ _**+ "为"* ] |
                "v1:7" Word [ "什"* "么"* "流"** ] |
                "v1:8" Word [ "浪"*** ] |
                "v1:9" Word [ _* "流"* "浪"* "远"* ] |
                "v1:10" Word [ "方"*** ] |
                "v1:11" Word [ _*** ] |
                "v1:12" Word [ _** "流"** ] |
                "v1:13" Word [ "浪"*** ] |
                "v1:14" Word [ _**+ "为" "了" ] |

                // Verse 2
                "v2:1" Word [ "天"* "空"* "飞"* "翔" "的" ] |
                "v2:2" Word [ "小"* "鸟"**+ ] |
                "v2:3" Word [ _**+ "为" "了" ] |
                "v2:4" Word [ "山"* "间"* "轻"* "流" "的" ] |
                "v2:5" Word [ "小"* "溪"**+ ] |
                "v2:6" Word [ _**+ "为"* ] |
                "v2:7" Word [ "了"** "宽"* "阔" "的" ] |
                "v2:8" Word [ "草"* "原"**+ ] |
                "v2:14" Word [ _*** ] |

                // Bridge + Reprise 1 (Page 2 line 3 -> Page 3 line 3)
                "b:1" Word [ _* "还"* "有"*+ "还" ] |
                "b:2" Word [ "有"*** ] |
                "b:3" Word [ _* "为"** "了"* ] |
                "b:4" Word [ "梦"* "中" "的" "橄"* "榄"* ] |
                "b:5" Word [ "树"** "橄"* "榄"* ] |
                "b:6" Word [ "树"*** ] |
                "b:7" Word [ _* "不"** "要"* ] |
                "b:8" Word [ "问"* "我"* "从"* "哪" "里" ] |
                "b:9" Word [ "来"*** ] |
                "b:10" Word [ _* "我"** "的"* ] |
                "b:11" Word [ "故"* "乡"** "在"* ] |
                "b:12" Word [ "远"*** ] |
                "b:13" Word [ "方"*** ] |
                "b:14" Word [ _*** ] |
                "b:15" Word [ _*** ] |
                "b:16" Word [ _* "为"* "什"*+ "么" ] |
                "b:17" Word [ "流"** "浪"** ] |
                "b:18" Word [ _* "为"* "什"*+ "么" ] |
                "b:19" Word [ "流"** "浪"** ] |
                "b:20" Word [ "远"*** ] |
                "b:21" Word [ "方"*** ] |
                "b:22" Word [ _*** ] |
                "b:23" Word [ _*** ] |
                "b:24" Word [ _*** ] |
                "b:25" Word [ _** "为"** ] |
                "b:26" Word [ "了"** "我"** ] |
                "b:27" Word [ "梦"*** ] |
                "b:28" Word [ "中"*** ] |
                "b:29" Word [ "的"*** ] |
                "b:30" Word [ _*** ] |
                "b:31" Word [ _** "橄"* "榄"* ] |
                "b:32" Word [ "树"*** ] |
                "b:33" Word [ _**+ "不" "要" ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:1" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ; "i:2" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:3" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:4" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:5" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:7" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ; "i:8" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:9" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ; "i:10" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:11" | ]
                    lyrics [ "i:11" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "Bm,E" | ]
                    guitar [ "Bm,E" | ]
                    lyrics [ "v1:1" | @ 1 3 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:2" | @ 1 3 ; "v2:2" | @ 2 ]
                } {
                    chord [ "E,Bm" | ]
                    guitar [ "E,Bm" | ]
                    lyrics [ "v1:3" | @ 1 3 ; "v2:3" | @ 2 ]
                } {
                    chord [ "Bm,E" | ]
                    guitar [ "Bm,E" | ]
                    lyrics [ "v1:4" | @ 1 3 ; "v2:4" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:5" | @ 1 3 ; "v2:5" | @ 2 ]
                } {
                    chord [ "D,Bm" | ]
                    guitar [ "D,Bm" | ]
                    lyrics [ "v1:6" | @ 1 3 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Bm,E" | ]
                    guitar [ "Bm,E" | ]
                    lyrics [ "v1:7" | @ 1 3 ; "v2:7" | @ 2 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:8" | @ 1 3 ; "v2:8" | @ 2 ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "v1:9" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:10" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:11" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "v1:12" | ]
                } {
                    chord [ "Bm,E" | ]
                    guitar [ "Bm,E" | ]
                    lyrics [ "v1:13" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 3 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "D,E" | ]
                    guitar [ "D,E" | ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "Bm,E" | ]
                    guitar [ "Bm,E" | ]
                    lyrics [ "b:8" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:9" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:10" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:11" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:12" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:13" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:14" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:15" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "b:16" | ]
                } {
                    chord [ "D,#Fm" | ]
                    guitar [ "D,#Fm" | ]
                    lyrics [ "b:17" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:18" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:19" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:20" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:21" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:22" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:23" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:24" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:25" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:26" | ]
                } {
                    chord [ "#Fm,G" | ]
                    guitar [ "#Fm,G" | ]
                    lyrics [ "b:27" | ]
                } {
                    chord [ "D,E" | ]
                    guitar [ "D,E" | ]
                    lyrics [ "b:28" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:29" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:30" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ]
                    lyrics [ "b:31" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "b:32" | ]
                } {
                    chord [ "E,Bm" | ]
                    guitar [ "E,Bm" | ]
                    lyrics [ "b:33" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:3" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:4" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:5" | ]
                } {
                    chord [ "A" 1 ]
                    guitar [ "A" 1 ; "i:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:7" | ]
                } {
                    chord [ "#Fm" 1 ]
                    guitar [ "#Fm" 1 ; "i:8" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:9" | ]
                } {
                    chord [ "E" 1 ]
                    guitar [ "E" 1 ; "i:10" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "i:11" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "o:end" | ]
                }
            ]}
        ]
        Form: intro verse verse bridge verse outro
    }
}
