use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 最后一次温柔 (One Last Tenderness) - 陈升 (Bobby Chen)
// Source: 艾斯音乐教室 C大调弹唱谱 (原调 1=E, C调指法 Capo 4, 4/4) — smusic110.pixnet.net/blog/posts/13154392521
// Lang: CN
// Status: playtest
// Tags: mandopop, folk, ballad
// Tier 2: Accurate Engraved Songbook (C-shape Capo 4 + Intro Melody TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "bccc8a23-54ec-4e15-b637-9417b79f9e49"
        Meta: C Major 4 _4 68
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                $duration = _1_2
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "Em,Am7" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 7- ) ] |
                "Dm7,G7" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 7- ) ] |
                "C,Em" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "Am,Am7/G" Chord [ ( 6: 3- 5 ) ( 6: 3- 5 7- /7- ) ] |
                "F,Am" Chord [ ( 4: 3 5 ) ( 6: 3- 5 ) ] |
                "Dm7,G" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 ) ] |
                "E,Am" Chord [ ( 3: 3 5 ) ( 6: 3- 5 ) ] |
                "Em,Am" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "F,G,C"
                    $duration = _1_4
                    Chord ( 4: 3 5 )
                    Chord ( 5: 3 5 )
                    $duration = _1_2
                    Chord ( 1: 3 5 ) |
                "C,C/B,Am"
                    $duration = _1_4
                    Chord ( 1: 3 5 )
                    Chord ( 1: 3 5 /7 )
                    $duration = _1_2
                    Chord ( 6: 3- 5 ) |
            ]}
            {guitar Guitar [
                Fretboard capo: 4
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                $duration = _1_2
                "F,G"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "Em,Am7"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "Am7;1" Shape ( _ 0 2 0 1 0 ) |
                "Dm7,G7"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "G7;1" Shape ( 3 2 0 0 0 1 ) |
                "C,Em"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "Em;2" Shape ( 0 2 2 0 0 0 ) |
                "Am,Am7/G"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "Am7/G;1" Shape ( 3 0 2 0 1 0 ) |
                "F,Am"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "Am;2" Shape ( _ 0 2 2 1 0 ) |
                "Dm7,G"
                    "Dm7;2" Shape ( _ _ 0 2 1 1 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "E,Am"
                    "E;1" Shape ( 0 2 2 1 0 0 )
                    "Am;3" Shape ( _ 0 2 2 1 0 ) |
                "Em,Am"
                    "Em;3" Shape ( 0 2 2 0 0 0 )
                    "Am;4" Shape ( _ 0 2 2 1 0 ) |
                "F,G,C"
                    $duration = _1_4
                    "F;3" Shape ( 0 2 2 1 0 0 ) +1
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    $duration = _1_2
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                "C,C/B,Am"
                    $duration = _1_4
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "C/B;1" Shape ( _ 2 0 0 1 0 )
                    $duration = _1_2
                    "Am;5" Shape ( _ 0 2 2 1 0 ) |
                $duration = _1_8
                // Intro melody TAB (7 bars from engraved lead sheet)
                "i:1" Pick [ _** _* _ 4@2 ] |
                "i:2" Pick [ 4@3*+ 2@1 2@0 2@1 2@0 3@2 ] |
                "i:3" Pick [ 3@0**+ _ 4@2 ] |
                "i:4" Pick [ 4@3*+ 2@1 2@0+ 2@1, 2@3 2@1 ] |
                "i:5" Pick [ 1@0**+ 3@0* ] |
                "i:6" Pick [ 1@1** 2@3* 2@0* ] |
                "i:7" Pick [ 2@1**+ _* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Intro bar 7 pickup -> Verse 1
                "i:7" Word [ _*** _* "当"* "你"* "要"* ] |

                // Verse (A + B, 9 bars, 2 passes)
                "v:1" Word [ "离"* "开"** _* "想"* "我"* "用"* "你"* ] |
                "v1:2" Word [ "最"* "后" "的" "温"* "柔"**+ "不" "论" "你"* ] |
                "v2:2" Word [ "最"* "后" "的" "温"* "柔"**+ "却" "忘" "了"* ] |
                "v1:3" Word [ "在"* "那" "里"*+ "不" "管" "是"* "在" "何" "时"* "我" "依" ] |
                "v2:3" Word [ "告"* "诉" "你"*+ "不" "应" "该"* "的" "是" "我"* "介" "入" ] |
                "v1:4" Word [ "然"* "爱"* "你"* "如"* "昔"** "我" "以" "为"* ] |
                "v2:4" Word [ "了"* "你"* "的"* "生"* "活"** "我" "以" "为"* ] |
                "v:5" Word [ "你"* "知"* "道"** "分"* "离"* "不"* "是"* ] |
                "v:6" Word [ "最"* "后" "的" "抉"* "择"**+ "却" "不" "敢"* ] |
                "v1:7" Word [ "告"* "诉" "你"*+ "不" "应" "该"* "的" "是" "我"* "怎" "么" ] |
                "v2:7" Word [ "告"* "诉" "你"*+ "其" "实" "我"* "想" "着" "你"* "怎" "么" ] |
                "v:8" Word [ "能"* "说"* "服"** "自"* "己"* "你"* "已"* ] |
                "v:9" Word [ "离"* "去"**+ _** _* "让"* ] |

                // Chorus (C, 8 bars, 2 passes)
                "c:1" Word [ "我"* "再"** "一"* "次"* "拥"** "抱"* ] |
                "c:2" Word [ "你"*** _** _* "倾"* ] |
                "c:3" Word [ "听"* "我"** "此"* "生"* "不"** "变"* ] |
                "c:4" Word [ "的"* "要"* "求"*** _* "为" "了" ] |
                "c:5" Word [ "不"* "让"** "你"* "轻"* "易"**+ ] |
                "c:6" Word [ "从" "我" "记" "忆" "中"* "抹"* "去"** "让"* "我"* ] |
                "c:7" Word [ "拥"* "有"* "最"* "后"* "爱"* "你"* "的"* "温"* ] |
                "c1:8" Word [ "柔"*** _* "当"* "你"* "要"* ] |
                "c2:8" Word [ "柔"*** _*** ] |

                // Outro Chorus (D, 7 bars)
                "o:1" Word [ "噢"*** _** _* "让"* ] |
                "o:2" Word [ "我"* "再"** "一"* "次"* "深"** "情"* ] |
                "o:3" Word [ "拥"** "抱"** "你"**+ "为" "了" ] |
                "o:4" Word [ "不"* "让"** "你"* "轻"* "易"**+ ] |
                "o:5" Word [ "从" "我" "记" "忆" "中"* "抹"* "去"** "让"* "我"* ] |
                "o:6" Word [ "永"* "远"* "占"* "有"* "想"* "你"* "的"* "权"* ] |
                "o:7" Word [ "利"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ; "i:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:3" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ; "i:4" | ]
                } {
                    chord [ "Em,Am7" | ]
                    guitar [ "Em,Am7" | ; "i:5" | ]
                } {
                    chord [ "Dm7,G7" | ]
                    guitar [ "Dm7,G7" | ; "i:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:7" | ]
                    lyrics [ "i:7" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C,Em" | ]
                    guitar [ "C,Em" | ]
                    lyrics [ "v:1" | ]
                } {
                    chord [ "Am,Am7/G" | ]
                    guitar [ "Am,Am7/G" | ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "F,Am" | ]
                    guitar [ "F,Am" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C,Em" | ]
                    guitar [ "C,Em" | ]
                    lyrics [ "v:5" | ]
                } {
                    chord [ "Am,Am7/G" | ]
                    guitar [ "Am,Am7/G" | ]
                    lyrics [ "v:6" | ]
                } {
                    chord [ "F,Am" | ]
                    guitar [ "F,Am" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ]
                    lyrics [ "v:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v:9" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "E,Am" | ]
                    guitar [ "E,Am" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "F,G,C" | ]
                    guitar [ "F,G,C" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C,C/B,Am" | ]
                    guitar [ "C,C/B,Am" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "o:6" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:7" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
