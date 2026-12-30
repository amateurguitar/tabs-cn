use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 分手总要在雨天 (Breakups Always Happen in the Rain) - 张学友 (Jacky Cheung)
// Source: 1=E 4/4 engraved 简谱 (52cmajor.com/tab/72415682694406157) + C调原版弹唱谱 Capo 4 (jita5.cc/jitapu/12278.html)
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, jacky-cheung
// Tier 2: Accurate Engraved Songbook (C-shape Capo 4 + 4-bar Intro TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "0e9dbcfe-accc-4eff-a0e9-94580a3530a3"
        Meta: C Major 4 _4 92
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Em7/B" Chord ( 3: 3- 5 7- /5 )
                "G/B" Chord ( 5: 3 5 /3 )
                "Am" Chord ( 6: 3- 5 )
                "G" Chord ( 5: 3 5 )
                "F" Chord ( 4: 3 5 )
                "Em7" Chord ( 3: 3- 5 7- )
                "Dm7" Chord ( 2: 3- 5 7- )
            ]}
            {guitar Guitar [
                Fretboard capo: 4
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Em7/B" Shape ( _ 2 0 0 0 0 )
                "G/B" Shape ( _ 2 0 0 3 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Em7" Shape ( 0 2 0 0 0 0 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                $duration = _1_8
                "i:1" Pick [ 5 4 1@3 3 (2 1) (2 1 *) 1@3 ] |
                "i:2" Pick [ 5 4 1@3 1@1 3 (2 1) 3 2@3 ] |
                "i:3" Pick [ 5 4 1@3 3 (2 1) (2 1 *) 1@3 ] |
                "i:4" Pick [ (6 4 3 2 1 **+) _* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 4 pickup -> Verse 1
                "i:4" Word [ _**+ _ "晨" ] |

                // Verse 1 (16 bars: Part A 1-8 + Part B 9-16)
                "v1:1" Word [ "曦" "细"* "雨" _ "重" "临" "在" ] |
                "v1:2" Word [ "这" "大"* "地" _* "人"* ] |
                "v1:3" Word [ "孤" "孤" "单" "单" "躲"* "避"* ] |
                "v1:4" Word [ _* _* _* _ "转" ] |
                "v1:5" Word [ "身" "刹" "那"* _ "在" "这" "熟" ] |
                "v1:6" Word [ "识"* "的"* "路"* "旁"* ] |
                "v1:7" Word [ "察" "觉" "身" "后" "路" "人" "是" "你" ] |
                "v1:8" Word [ _* _* _* _ "如" ] |
                "v1:9" Word [ "一" "套"* "戏" _ "重" "逢" "在" ] |
                "v1:10" Word [ "这" "旧"* "地" _* "而"* ] |
                "v1:11" Word [ "彼" "此" "不" "知" "怎"* "预" "备" ] |
                "v1:12" Word [ _* _* _* _ "一" ] |
                "v1:13" Word [ "些"* "叹" "气" _ "跟" "一" "串" ] |
                "v1:14" Word [ "慰"*+ "问" _* _* ] |
                "v1:15" Word [ "和" "随" "便" "说" "一"* "些" "赞" ] |
                "v1:16" Word [ "美"*** ] |

                // Verse 2 (16 bars: Part A 1-8 + Part B 9-16)
                "v2:1" Word [ "一" "个"* "我" _ "言" "词" "渐" ] |
                "v2:2" Word [ "觉" "乏"* "味" _* "人"* ] |
                "v2:3" Word [ "不" "知" "怎" "么" "逃"* "避"* ] |
                "v2:4" Word [ _* _* _* _ "终" ] |
                "v2:5" Word [ "于" "看" "见"* _ "在" "这" "熟" ] |
                "v2:6" Word [ "识"* "的"* "路"* "旁"* ] |
                "v2:7" Word [ "那" "个" "他" "静" "静" "凝" "望" "你" ] |
                "v2:8" Word [ _* _* _* _ "而" ] |
                "v2:9" Word [ "一" "个"* "你" _ "重" "离" "别" ] |
                "v2:10" Word [ "这" "旧"* "地" _* "临"* ] |
                "v2:11" Word [ "走" "的" "一" "刻" "亲"* "近" "地" ] |
                "v2:12" Word [ _* _* _* _ "轻" ] |
                "v2:13" Word [ "轻"* "送" "我" _ "多" "真" "挚" ] |
                "v2:14" Word [ "慰"*+ "问" _* _* ] |
                "v2:15" Word [ "犹" "如" "逝" "去" "当"* "天" "语" ] |
                "v2:16" Word [ "气"*** ] |

                // Pre-Chorus (9 bars; bar 9 pickup -> Chorus)
                "pc:1" Word [ _* "为"* "何"* "你" "眼" ] |
                "pc:2" Word [ "光"* "年" "月"* "未" "变"* ] |
                "pc:3" Word [ "思" "忆" "怎" "么" "要" "再" "返" "旧" ] |
                "pc:4" Word [ "年"** _* _* ] |
                "pc:5" Word [ _* "你" "说" "要" "走" "的"* ] |
                "pc:6" Word [ "一"* "晚"* "连" "绵" "夜" "雨" ] |
                "pc:7" Word [ _* "也" "似" "这"* "天"* ] |
                "pc:8" Word [ _*** ] |
                "pc:9" Word [ _* _* _ "总" "要" "在" ] |

                // Chorus (8 bars; passes 1, 2, 3)
                "c:1" Word [ "雨"*+ "天" _ "逃" "避" "某" ] |
                "c:2" Word [ "段" "从" "前"* _ "但" "雨" "点" ] |
                "c:3" Word [ "偏" "偏" "促" "使" "这" "样" "遇" "见" ] |
                "c:4" Word [ _* _* _ "总" "要" "在" ] |
                "c:5" Word [ "雨"*+ "天" _ "人" "便" "挂" ] |
                "c12:6" Word [ "念" "从" "前"* _ "在" "痛" "哭" ] |
                "c3:6" Word [ "念" "从" "前"* _ "是" "你" "的" ] |
                "c12:7" Word [ "拥" "抱" "告" "别" "后" "从" "没" "再" ] |
                "c3:7" Word [ "一" "切" "告" "别" "在" "雨" "天"* ] |
                "c1:8" Word [ "见"** _** ] |
                "c2:8" Word [ "见"** _ "总" "要" "在" ] |
                "c3:8" Word [ _*** ] |

                // Interlude bar 3 pickup -> Verse 2
                "int:3" Word [ _**+ _ "而" ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:3" | ]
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
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em7/B" 1 ]
                    guitar [ "Em7/B" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "Em7/B" 1 ]
                    guitar [ "Em7/B" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ]
                }
            ]}
            {bridge PreChorus [
                {
                    chord [ "Em7/B" 1 ]
                    guitar [ "Em7/B" 1 ]
                    lyrics [ "pc:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "pc:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "pc:3" | ]
                } {
                    chord [ "Em7/B" 1 ]
                    guitar [ "Em7/B" 1 ]
                    lyrics [ "pc:4" | ]
                } {
                    chord [ "Em7/B" 1 ]
                    guitar [ "Em7/B" 1 ]
                    lyrics [ "pc:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "pc:6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "pc:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "pc:9" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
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
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "c12:6" | @ 1 2 ; "c3:6" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c12:7" | @ 1 2 ; "c3:7" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ; "c3:8" | @ 3 ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "int:3" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                }
            ]}
        ]
        Form: intro verse bridge chorus interlude verse bridge chorus chorus outro
    }
}
