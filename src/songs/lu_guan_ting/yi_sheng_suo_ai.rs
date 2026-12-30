use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 一生所爱 (Love of a Lifetime) - 卢冠廷 (Lowell Lo)
// Source: 一生所爱 (one take raw demo) G调指法弹唱谱 (1=bG / G-shape, 4/4, 编配: 沈亮) — 52cmajor.com/tab/72415682698539014 (jitaba.cn)
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, soundtrack, fingerstyle
// Tier 2: Accurate Engraved Songbook (G-shape Capo 0; tune half-step down for 1=bG studio demo + Intro & Outro harmonic TAB)
pub fn new_tab() -> Tab {
    tab! {
        "94e914d0-f39a-40c8-b191-782fb822462a"
        Meta: E Minor 4 _4 68
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "D69add11" Chord ( 5: 3 5 )
                "Cmaj7" Chord ( 4: 3 5 7 )
                "Gadd13" Chord ( 1: 3 5 )
                $duration = _1_2
                "Gadd13,Em" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
                "D69add11,Cmaj7" Chord [ ( 5: 3 5 ) ( 4: 3 5 7 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "D69add11" Shape ( _ 5 4 0 0 0 )
                "Cmaj7" Shape ( _ 3 2 0 0 0 )
                "Gadd13" Shape ( 3 2 0 0 0 0 )
                $duration = _1_2
                "Gadd13,Em"
                    "Gadd13;1" Shape ( 3 2 0 0 0 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "D69add11,Cmaj7"
                    "D69add11;1" Shape ( _ 5 4 0 0 0 )
                    "Cmaj7;1" Shape ( _ 3 2 0 0 0 ) |
                $duration = _1_16
                // Signature alternating-bass Intro TAB + sliding double-stops
                "i:1" Pick [ 6* 3 2 4* 1 2 5* 2 1 4* 2@3 1@2 ] |
                "i:2" Pick [ 6* 3 2 4* 1 2 5* (1@5 2@7) (1@8 2@7) (4 1@8 2@9 *) 1@10* ] |
                // Outro 12th-fret natural harmonics & low E resolution
                "o:3" Pick [ 6* 3 2 4* 1 2 5* 2 1 4* 3@12 2@12 ] |
                "o:4" Pick [ 1@12** 6@0*** _** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (@ 1) & Verse 2 (@ 2) — exact barlines & beat-4 pickups
                "v1:1" Word [ "从" "前"*+ "现"* "在"* "过" "去" "了"* "再"* "不"* ] |
                "v1:2" Word [ "来"***+ _** ] |
                "v1:3" Word [ "红" "红"*+ "落" "叶"*+ "长" "埋"*+ "尘"* "土"* ] |
                "v1:4" Word [ "内"***+ "开" "始" "终" "结" ] |
                "v1:5" Word [ "总"* "是"*** _* _ "没" "变"* ] |
                "v1:6" Word [ "改"*** _** "天" "边" "的" "你" ] |
                "v1:7" Word [ "漂"* "泊"*** _* "在"* "白"* ] |
                "v1:8" Word [ "云"* "外"*** _* _** ] |

                "v2:1" Word [ "情" "人"*+ "别"* "后"* "永"* "远"* "再"* "不"* ] |
                "v2:2" Word [ "来"***+ _** ] |
                "v2:3" Word [ "无" "言"*+ "独" "坐"*+ "放" "眼"*+ "尘"* "世"* ] |
                "v2:4" Word [ "外"***+ "鲜" "花" "虽" "会" ] |
                "v2:5" Word [ "凋"* "谢"*** _* _ "但" "会"* ] |
                "v2:6" Word [ "开"*** _** "一" "生" "所" "爱" ] |
                "v2:7" Word [ "隐"* "约"*** _* "在"* "白"* ] |
                "v2:8" Word [ "云"* "外"*** _* _** ] |

                // Chorus (shared across passes 1, 2, 3; bar 8 volta 3 picks up into Coda)
                "c:1" Word [ "苦"* "海"*** _* "翻"*+ "起" ] |
                "c:2" Word [ "爱"* "恨"*** _* _* "在" "世" ] |
                "c:3" Word [ "间"***+ "难" "逃" "避"* ] |
                "c:4" Word [ "命"* "运"*** _* _* "相"* ] |
                "c:5" Word [ "亲"***+ "竟"* "不"* ] |
                "c:6" Word [ "可"* "接"* "近"** _** "或"* "我"* ] |
                "c:7" Word [ "应"* "该"**+ "相"* "信"**+ ] |
                "c12:8" Word [ "是"* "缘"* "分"*** _** ] |
                "c3:8" Word [ "是"* "缘"* "分"*** _ "或" "我"* ] |

                // Outro (Coda)
                "o:1" Word [ "应"* "该"***+ _* ] |
                "o:2" Word [ "相"** "信"** _** "是"* "缘"* ] |
                "o:3" Word [ "分"***+ _** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:2" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "D69add11" 1 ]
                    guitar [ "D69add11" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "D69add11" 1 ]
                    guitar [ "D69add11" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Gadd13" 1 ]
                    guitar [ "Gadd13" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "Gadd13" 1 ]
                    guitar [ "Gadd13" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Gadd13,Em" | ]
                    guitar [ "Gadd13,Em" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "D69add11,Cmaj7" | ]
                    guitar [ "D69add11,Cmaj7" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c12:8" | @ 1 2 ; "c3:8" | @ 3 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "D69add11" 1 ]
                    guitar [ "D69add11" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "o:3" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "o:4" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus chorus outro
    }
}
