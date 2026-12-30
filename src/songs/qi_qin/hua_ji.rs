use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 花祭 (Hua Ji) - 齐秦 (Chyi Chin)
// Source: Guitar-Books-07.pdf pp.43-47 (book pp.373-377, 1=G, Capo 0, 4/4)
// Lang: CN
// Status: playtest
// Tags: mandopop, folk, ballad, classic, qi-qin
// Tier 2: Photo-Books Songbook (G-shape Capo 0 + 10-bar Intro TAB + 8-bar Solo TAB + exact barlines & voltas)
pub fn new_tab() -> Tab {
    tab! {
        "a2d0a42e-e259-4d2d-b43d-7dbb00d49962"
        Meta: G Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "Em" Chord ( 6: 3- 5 )
                "D" Chord ( 5: 3 5 )
                "D7" Chord ( 5: 3 5 7- )
                "C" Chord ( 4: 3 5 )
                "Bm" Chord ( 3: 3- 5 )
                "Am" Chord ( 2: 3- 5 )
                $duration = _1_2
                "Bm,Em" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "G,C" Chord [ ( 1: 3 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                "D7" Shape ( _ 5 4 5 3 5 )
                "C" Shape ( _ 3 2 0 1 0 )
                "Bm" Shape ( _ 0 2 2 1 0 ) +2
                "Am" Shape ( _ 0 2 2 1 0 )
                $duration = _1_2
                "Bm,Em"
                    "Bm;1" Shape ( _ 0 2 2 1 0 ) +2
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "G,C"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "C;1" Shape ( _ 3 2 0 1 0 ) |

                // 10-bar Intro melody TAB (p.43)
                $duration = _1_16
                "i:1" Pick [ _*** _** _* 3@2 3@4 ] |
                "i:2" Pick [ 4@2*** 4@2** _* 3@0 3@2 ] |
                "i:3" Pick [ 3@4*** 3@4** _* 3@2 3@4 ] |
                "i:4" Pick [ 4@2*** 4@2* 3@0** 3@2* ] |
                "i:5" Pick [ 2@0* 2@3* 2@3*** _* 3@2 3@4 ] |
                "i:6" Pick [ 4@2*** 4@2* 3@0** 3@2* ] |
                "i:7" Pick [ 4@0**+ 4@2* 4@2*** ] |
                "i:8" Pick [ 5@2* 4@0* 4@0* 4@2* 4@2* 3@0* 3@0* 3@2* ] |
                "i:9" Pick [ 3@2* 2@0* 2@0* 2@3* 2@3* 1@0* 1@0* 1@3* ] |
                "i:10" Pick [ (5@5 4@4 3@5 2@3 1@5 ***) (5@5 4@4 3@5 2@3 1@5 **) _** ] |

                // 8-bar Interlude / Solo melody TAB (pp.45-46)
                "s:1" Pick [ 4@2* 3@0* 2@0* 1@0* 2@0* 3@0** 3@0 3@2 ] |
                "s:2" Pick [ 4@0**+ 4@2* 4@2** 3@2* 3@4* ] |
                "s:3" Pick [ 4@2* 3@0* 2@0* 1@0* 2@0* 3@0** 3@2 3@2 ] |
                "s:4" Pick [ 3@4* 2@3* 2@0* 2@0*** 3@2 3@4 ] |
                "s:5" Pick [ 4@2* 3@0* 2@0* 1@0* 2@0** 3@0* 3@2 3@4 ] |
                "s:6" Pick [ 2@0* 1@1** 1@0* 1@0** 2@0* 1@1* ] |
                "s:7" Pick [ 2@0** 2@0** 2@0** 2@0** ] |
                "s:8" Pick [ 2@0 2@1 2@1 2@0 3@2 3@2 3@0 3@0 3@2 3@2 3@0 3@2 3@0 3@0 4@4* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Intro bar 10 pickup -> Verse
                "v:pickup" Word [ _*** _** _* "你"* ] |

                // Verse (8 bars; passes 1 & 3 share Volta 1, passes 2 & 4 share Volta 2)
                "v1:1" Word [ "是" "不" "是"* "不" "愿" "意"* _** _* "留" "下" ] |
                "v2:1" Word [ "为" "什" "么"* "不" "愿" "意"* _** _* "留" "下" ] |
                "v:2"  Word [ "来"**+ "陪"* "我"** _* "你"* ] |
                "v1:3" Word [ "是" "不" "是"* "春" "天" "一"* "过"* "就"* "要"* "走"* ] |
                "v3:3" Word [ "是" "不" "是"* "春" "天" "一"* "过"* "一" "定" "要"* "走"* ] |
                "v2:3" Word [ "是" "不" "是"* "就" "这" "样"* "轻"** "易"* "放"* ] |
                "v1:4" Word [ "开"*** _*** ] |
                "v3:4" Word [ "开"*** _** _* "真"* ] |
                "v2:4" Word [ "弃"*** _*** ] |
                "v1:5" Word [ "真"* "心" "的" "花"* "才" "开"*+ _* "你" "却" "要"* ] |
                "v3:5" Word [ "心" "的" "花"* "才" "开"** _*+ "你" "却" "要"* ] |
                "v2:5" Word [ "花"* "开"* "的"* "时"* "候"* _* "就" "这" "样"* ] |
                "v1:6" Word [ "随"* "候" "鸟" "飞"** "走"*** ] |
                "v2:6" Word [ "悄"* "悄"* "离"* "开"* "我"*** ] |
                // Volta 1 (passes 1 & 3)
                "v1:7" Word [ "留" "下" "来"**+ _*** ] |
                "v1:8" Word [ "留" "下" "来"**+ _** _* "你"* ] |
                // Volta 2 (pass 2)
                "v2:7" Word [ "离" "开" "我"**+ _** _* "离" "开" ] |
                "v2:8" Word [ "我"*** _*** ] |

                // Chorus (8 bars; pass 1 "牵挂", pass 2 "理由")
                "c:1"  Word [ "太"* "多"* "太" "多" "的"* "话"**+ "我" "还" ] |
                "c:2"  Word [ "没" "有" "说"**+ _*** ] |
                "c1:3" Word [ "太"* "多"* "太" "多" "牵"* "挂"**+ "值" "得" ] |
                "c2:3" Word [ "太"* "多"* "太" "多" "理"* "由"**+ "值" "得" ] |
                "c:4"  Word [ "你" "留" "下"**+ _*** ] |
                "c:5"  Word [ "花"* "开"* "的" "时" "候"* _** _* "你" "却" ] |
                "c:6"  Word [ "离"** "开"** "我"*** ] |
                "c:7"  Word [ "离" "开" "我"**+ _*** ] |
                "c1:8" Word [ "离" "开" "我"**+ _** _* "你"* ] |
                "c2:8" Word [ "离" "开" "我"**+ _*** ] |

                // Final Chorus volta 5 & 6 + Outro (pp.46-47)
                "cf5:7" Word [ "离" "开" "我"**+ _** _* "离" "开" ] |
                "cf5:8" Word [ "我"*** _*** ] |
                "o:1"   Word [ "离" "开" "我"**+ _*** ] |
                "o:2"   Word [ "离" "开" "我"**+ _** _* "喔"* ] |
                "o:3"   Word [ "喔"*** _*** ] |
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
                    guitar [ "Em" 1 ; "i:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:6" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:7" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:9" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ; "i:10" | ]
                    lyrics [ "v:pickup" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:1" | @ 1 3 ; "v2:1" | @ 2 4 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v:2" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 4 ; "v3:3" | @ 3 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 4 ; "v3:4" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 4 ; "v3:5" | @ 3 ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "v1:6" | @ 1 3 ; "v2:6" | @ 2 4 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:7" | @ 1 3 ; "v2:7" | @ 2 4 ]
                } {
                    chord [ "D" 1 @ 1 2 3 ; "G,D" | @ 4 ]
                    guitar [ "D" 1 @ 1 2 3 ; "G,D" | @ 4 ]
                    lyrics [ "v1:8" | @ 1 3 ; "v2:8" | @ 2 4 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:3" | @ 1 3 ; "c2:3" | @ 2 4 ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Bm,Em" | ]
                    guitar [ "Bm,Em" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:7" | @ 1 2 4 ; "cf5:7" | @ 3 ]
                } {
                    chord [ "D" 1 @ 1 2 3 ; "Am" 1 @ 4 ]
                    guitar [ "D" 1 @ 1 2 3 ; "Am" 1 @ 4 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ; "cf5:8" | @ 3 ; "o:1" | @ 4 ]
                }
            ]}
            {solo Solo [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:1" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "s:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "s:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:5" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:6" | ]
                } {
                    chord [ "Bm" 1 ]
                    guitar [ "Bm" 1 ; "s:7" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "s:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G,C" | ]
                    guitar [ "G,C" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                }
            ]}
        ]
        Form: intro verse verse chorus verse verse chorus solo chorus chorus outro
    }
}
