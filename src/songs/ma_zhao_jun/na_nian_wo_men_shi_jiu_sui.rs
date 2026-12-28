use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 那年我们十九岁 (When We Were Nineteen) - 马兆骏 (Ma Zhaojun)
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Chinese/那年我们十九岁.md (木吉他弹唱100之89, 1=G)
// Lang: CN
// Status: playtest
// Tags: folk, taiwan, classic
// Tier 1: Merged Songbook (Verse x2 + Pre-Chorus + Chorus x2)
pub fn new_tab() -> Tab {
    tab! {
        "7e3b9c42-1a6d-4f80-b5e2-8c4d1a9f6e30"
        Meta: G Major 4 _4 84
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "G" Chord ( 1: 3 5 )
                "D" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,D" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "Am,A" Chord [ ( 2: 3- 5 ) ( 2: 3 5 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "G,Em" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "G,D"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "C,D"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D;2" Shape ( _ _ 0 2 3 2 ) |
                "Am,A"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "A;1" Shape ( _ 0 2 2 2 0 ) |
                "C,G"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "G,Em"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ "那" "一" "段" "骑" "机" "车" "的" "往" ] |
                "v1:2" Word [ "事"**+ _* ] |
                "v1:3" Word [ "享" "受" "速" "度" "享" "受" "着" "友" ] |
                "v1:4" Word [ "情"**+ _* ] |
                "v1:5" Word [ "享" "受" "创" "作" "享" "受"* _ ] |
                "v1:6" Word [ "共" "同" "的" "未" "来"** ] |
                "v1:7" Word [ "生" "活" "是" "如" "此" "地" "自"* ] |
                "v1:8" Word [ "由"**+ _* ] |

                // Verse 2
                "v2:1" Word [ "那" "一" "段" "骑" "机" "车" "的" "往" ] |
                "v2:2" Word [ "事"**+ _* ] |
                "v2:3" Word [ "随" "着" "周" "遭" "一" "直" "在" "改" ] |
                "v2:4" Word [ "变"**+ _* ] |
                "v2:5" Word [ "你" "对" "未" "来" "还" "要"* _ ] |
                "v2:6" Word [ "祈" "求" "些" "什" "么"** ] |
                "v2:7" Word [ "将" "来" "有" "天" "我" "们" "会" "老" ] |
                "v2:8" Word [ "化"**+ _* ] |

                // Pre-Chorus
                "p:1" Word [ "你" "还" "要" "去" "承" "诺" "些" "什" ] |
                "p:2" Word [ "么"** "你" "知" "道" "我" ] |
                "p:3" Word [ "们" "都" "已" "长" "大"** ] |
                "p:4" Word [ "你" "还" "要" "告" "诉" "我" "些" "什" ] |
                "p:5" Word [ "么"** _** ] |
                "p:6" Word [ "是" "梦" "想" "还" "是" "谎"* _ ] |
                "p:7" Word [ "言"**+ _* ] |

                // Chorus 1
                "c1:1" Word [ "度" "过" "高" "山" "和" "海"* _ ] |
                "c1:2" Word [ "洋"** "岁" "月" "就" "此" ] |
                "c1:3" Word [ "流" "过" "在" "眼" "前"** ] |
                "c1:4" Word [ "还" "记" "得" "我" "们" "偷" "偷" "摸" ] |
                "c1:5" Word [ "摸" "学" "抽" "烟"** _ ] |
                "c1:6" Word [ "那" "年" "我" "们" "十" "九"* _ ] |
                "c1:7" Word [ "岁"*** ] |

                // Chorus 2
                "c2:1" Word [ "经" "过" "风" "霜" "和" "磨"* _ ] |
                "c2:2" Word [ "炼"** "如" "今" "谁" "也" ] |
                "c2:3" Word [ "无" "法" "再" "改" "变"** ] |
                "c2:4" Word [ "还" "记" "得" "我" "们" "一" "起" "许" ] |
                "c2:5" Word [ "下" "心" "愿"** _* ] |
                "c2:6" Word [ "那" "年" "我" "们" "十" "九"* _ ] |
                "c2:7" Word [ "岁"*** ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Am,A" | ]
                    guitar [ "Am,A" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {pre_chorus PreChorus [
                {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "p:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "p:2" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "p:3" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "p:4" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "p:5" | ]
                } {
                    chord [ "Am,A" | ]
                    guitar [ "Am,A" | ]
                    lyrics [ "p:6" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "p:7" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G,D" | ]
                    guitar [ "G,D" | ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ]
                } {
                    chord [ "C,D" | @ 1 ; "G,Em" | @ 2 ]
                    guitar [ "C,D" | @ 1 ; "G,Em" | @ 2 ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ]
                }
            ]}
        ]
        Form: verse verse pre_chorus chorus chorus
    }
}
