use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 每天爱你多一些 (Love You More Every Day) - 张学友 (Jacky Cheung)
// Source: C调弹唱六线谱 (1=bD, Capo 1, 4/4) — jita5.cc/jitapu/10961.html
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, jacky-cheung
// Tier 2: Accurate Engraved Songbook (C-shape Capo 1 + 8-bar Intro TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "a93c12b7-ed40-4eac-8be4-b8dd79a24fc2"
        Meta: C Major 4 _4 70
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "G" Chord ( 5: 3 5 )
                "G7" Chord ( 5: 3 5 7- )
                "Gsus4" Chord ( 5: 4 5 )
                "Am" Chord ( 6: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "Fmaj7" Chord ( 4: 3 5 7 )
                "Dm" Chord ( 2: 3- 5 )
                "Dmmaj7" Chord ( 2: 3- 5 7 )
                "Dm7" Chord ( 2: 3- 5 7- )
                "Dm6" Chord ( 2: 3- 5 6 )
                "E" Chord ( 3: 3 5 )
                "A7" Chord ( 6: 3 5 7- )
                $duration = _1_2
                "Dm,G7" Chord [ ( 2: 3- 5 ) ( 5: 3 5 7- ) ] |
                "Dm6,G" Chord [ ( 2: 3- 5 6 ) ( 5: 3 5 ) ] |
                "C,Em" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "Am,F" Chord [ ( 6: 3- 5 ) ( 4: 3 5 ) ] |
                "F,E" Chord [ ( 4: 3 5 ) ( 3: 3 5 ) ] |
                "G,Gsus4" Chord [ ( 5: 3 5 ) ( 5: 4 5 ) ] |
                "G,C" Chord [ ( 5: 3 5 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 1
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "G7" Shape ( 3 2 0 0 0 1 )
                "Gsus4" Shape ( 3 _ 0 0 1 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Fmaj7" Shape ( _ _ 3 2 1 0 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Dmmaj7" Shape ( _ _ 0 2 2 1 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                "Dm6" Shape ( _ _ 0 2 0 1 )
                "E" Shape ( 0 2 2 1 0 0 )
                "A7" Shape ( _ 0 2 0 2 0 )
                $duration = _1_2
                "Dm,G7"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "Dm6,G"
                    "Dm6;1" Shape ( _ _ 0 2 0 1 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "C,Em"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Am,F"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1 |
                "F,E"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "E;1" Shape ( 0 2 2 1 0 0 ) |
                "G,Gsus4"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "Gsus4;1" Shape ( 3 _ 0 0 1 3 ) |
                "G,C"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_8
                "i:1" Pick [ (5 1@3) 4 3 2 1@3* _* ] |
                "i:2" Pick [ (6 1) 4 2@3 3 1* _* ] |
                "i:3" Pick [ (5 1@3) 4 2 3 1@3*+ 3 ] |
                "i:4" Pick [ 4@2 3@0 1@7 1@3 2@0 1@0 _* ] |
                "i:5" Pick [ (5 1@3) 4 2 3 1@3* 1@0* ] |
                "i:6" Pick [ 2@3* 2@1 2@3 1@1 1@0 2@3 2@1 ] |
                "i:7" Pick [ (4 2) 3 4 1@1 1@1 2@2 2@2* ] |
                "i:8" Pick [ 6 5 4 3 (2 1) 3 (2 1) 3 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 8 pickup -> Verse A
                "i:8" Word [ _* _ "无" "求" "什"* "么" ] |

                // Verse A (1st verse opening, bars 1-8; bar 8 Segno pickup enters Verse B)
                "va:1" Word [ _* _ "无" "求" "什"* "么" ] |
                "va:2" Word [ _* _ "突" "破" "天"* "地" ] |
                "va:3" Word [ _* _ "但" "求" "夜"* "深" ] |
                "va:4" Word [ _* _ "奔" "波"* "以" "后" ] |
                "va:5" Word [ _* _ "能" "望"* "见" "你" ] |
                "va:6" Word [ _* _* _* "你" "可" ] |
                "va:7" Word [ _* "否"* "知" "道" "爱"* ] |
                "va:8" Word [ _* _ "平" "凡" "亦"* "可" ] |

                // Verse B (bars 1-8; pass 1 = 平淡亦可, pass 2 = 财是什么 after D.S.)
                "vb1:1" Word [ _* _ "平" "淡" "亦"* "可" ] |
                "vb1:2" Word [ _* _ "自" "有" "天"* "地" ] |
                "vb1:3" Word [ _* _ "但" "求" "日"* "出" ] |
                "vb1:4" Word [ _* _ "清" "早"* "到" "后" ] |
                "vb1:5" Word [ _* _ "能" "望"* "见" "你" ] |
                "vb1:6" Word [ _* _* _ "那" "已" "经" ] |
                "vb1:7" Word [ _* _* _ "很" "好"* ] |
                "vb1:8" Word [ "过"** _** ] |

                "vb2:1" Word [ _* _ "财" "是" "什"* "么" ] |
                "vb2:2" Word [ _* _ "是" "好" "滋"* "味" ] |
                "vb2:3" Word [ _* _ "但" "如" "再"* "生" ] |
                "vb2:4" Word [ _* _ "朝" "朝"* "每" "夜" ] |
                "vb2:5" Word [ _* _ "能" "望"* "见" "你" ] |
                "vb2:6" Word [ _* _* _ "那" "更" "加" ] |
                "vb2:7" Word [ _* _* _ "的" "好"* ] |
                "vb2:8" Word [ "过"** _** ] |

                // D.S. pickup bar before Verse B pass 2
                "ds:pickup" Word [ _* _ "名" "是" "什"* "么" ] |

                // Pre-Chorus (9 bars)
                "pc:1" Word [ _* _ "当" "身" "边" "的"* ] |
                "pc:2" Word [ "一"*+ "切" "如"* "风"* ] |
                "pc:3" Word [ _* _ "是" "你"* "让" "我" ] |
                "pc:4" Word [ "找"* "到"* "根"* "蒂"* ] |
                "pc:5" Word [ _* "不"* "愿"* "离" "开" ] |
                "pc:6" Word [ _* "只"* "愿"* "留" "住" ] |
                "pc:7" Word [ _* "情"* "是" "永"*+ ] |
                "pc:8" Word [ "不"* "枯"* "萎"** ] |
                "pc:9" Word [ _* _* _ "而" "每" "过" ] |

                // Chorus (8 bars; passes 1 & 3 = first half, passes 2 & 4 = second half)
                "c:1" Word [ "一" "天" "每" "一" "天"* "这"* ] |
                "c:2" Word [ "醉"* "者"* _ "便" "爱" "你" ] |
                "c:3" Word [ "多"* "些"* "再" "多" "些" "至" ] |
                "c1:4" Word [ "满"* "泻"* _ "我" "发" "觉" ] |
                "c2:4" Word [ "满"* "泻"* _ "我" "最" "爱" ] |
                "c1:5" Word [ "我" "最" "爱" "与" "你"* "编" "写" ] |
                "c2:5" Word [ "你" "与" "我" "这" "生"* "一" "起" ] |
                "c1:6" Word [ _* "歌"* "曲"* _ "以" ] |
                "c2:6" Word [ _* "度"* "过"* _ "哪" ] |
                "c1:7" Word [ "后"* "明" "天"*+ _ "的" ] |
                "c2:7" Word [ "惧"* "明" "天"*+ _ "风" ] |
                "c1:8" Word [ "深"* "夜"* _ "而" "每" "过" ] |
                "c2:8" Word [ "高"* "路" "斜"*+ _* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:2" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:3" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:5" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:6" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ; "i:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:8" | ]
                    lyrics [ "i:8" | ]
                }
            ]}
            {verse_a VerseA [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "va:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "va:2" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "va:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "va:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "va:5" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "va:6" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "va:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "va:8" | ]
                }
            ]}
            {verse_b VerseB [
                {
                    chord [ "G" 1 @ 2 ]
                    guitar [ "G" 1 @ 2 ]
                    lyrics [ "ds:pickup" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb1:1" | @ 1 ; "vb2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "vb1:2" | @ 1 ; "vb2:2" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "vb1:3" | @ 1 ; "vb2:3" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "vb1:4" | @ 1 ; "vb2:4" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "vb1:5" | @ 1 ; "vb2:5" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb1:6" | @ 1 ; "vb2:6" | @ 2 ]
                } {
                    chord [ "Dm,G7" | ]
                    guitar [ "Dm,G7" | ]
                    lyrics [ "vb1:7" | @ 1 ; "vb2:7" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb1:8" | @ 1 ; "vb2:8" | @ 2 ]
                }
            ]}
            {bridge PreChorus [
                {
                    chord [ "Fmaj7" 1 ]
                    guitar [ "Fmaj7" 1 ]
                    lyrics [ "pc:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:2" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "pc:3" | ]
                } {
                    chord [ "A7" 1 ]
                    guitar [ "A7" 1 ]
                    lyrics [ "pc:4" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "pc:5" | ]
                } {
                    chord [ "Dmmaj7" 1 ]
                    guitar [ "Dmmaj7" 1 ]
                    lyrics [ "pc:6" | ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "pc:7" | ]
                } {
                    chord [ "Dm6,G" | ]
                    guitar [ "Dm6,G" | ]
                    lyrics [ "pc:8" | ]
                } {
                    chord [ "Gsus4" 1 ]
                    guitar [ "Gsus4" 1 ]
                    lyrics [ "pc:9" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C,Em" | ]
                    guitar [ "C,Em" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C,Em" | ]
                    guitar [ "C,Em" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "c1:4" | @ 1 3 ; "c2:4" | @ 2 4 ]
                } {
                    chord [ "F,E" | ]
                    guitar [ "F,E" | ]
                    lyrics [ "c1:5" | @ 1 3 ; "c2:5" | @ 2 4 ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "c1:6" | @ 1 3 ; "c2:6" | @ 2 4 ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "c1:7" | @ 1 3 ; "c2:7" | @ 2 4 ]
                } {
                    chord [ "G,Gsus4" | @ 1 3 ; "G,C" | @ 2 4 ]
                    guitar [ "G,Gsus4" | @ 1 3 ; "G,C" | @ 2 4 ]
                    lyrics [ "c1:8" | @ 1 3 ; "c2:8" | @ 2 4 ]
                }
            ]}
        ]
        Form: intro verse_a verse_b bridge chorus chorus verse_b bridge chorus chorus
    }
}
