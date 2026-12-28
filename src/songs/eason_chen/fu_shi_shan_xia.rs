use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 富士山下 (Under Mount Fuji) - 陈奕迅 (Eason Chen)
// Source: Obsidian Notes/Learnings/Guitar/Tabs/Eason-Chen/富士山下.md
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, eason
// Tier 1: Merged Songbook (Verse x2 + Chorus x2 + Outro)
pub fn new_tab() -> Tab {
    tab! {
        "d18a6c4e-9b23-4f71-8e50-3c9a2d7b4e16"
        Meta: F Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "F" Chord ( 1: 3 5 )
                "Dm" Chord ( 6: 3- 5 )
                "Bb" Chord ( 4: 3 5 )
                "Am" Chord ( 3: 3- 5 )
                "Gm" Chord ( 2: 3- 5 )
                "C7" Chord ( 5: 3 5 7- )
                "C" Chord ( 5: 3 5 )
                $duration = _1_2
                "Gm7,C7" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 7- ) ] |
                "Bb,C" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "Bb,Bbm" Chord [ ( 4: 3 5 ) ( 4: 3- 5 ) ] |
                "Bb,C7" Chord [ ( 4: 3 5 ) ( 5: 3 5 7- ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Bb" Shape ( _ 0 2 2 2 0 ) +1
                "Am" Shape ( _ 0 2 2 1 0 )
                "Gm" Shape ( 0 2 2 0 0 0 ) +3
                "C7" Shape ( _ 3 2 3 1 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                $duration = _1_2
                "Gm7,C7"
                    "Gm7;1" Shape ( 0 2 0 0 0 0 ) +3
                    "C7;1" Shape ( _ 3 2 3 1 0 ) |
                "Bb,C"
                    "Bb;1" Shape ( _ 0 2 2 2 0 ) +1
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                "Bb,Bbm"
                    "Bb;2" Shape ( _ 0 2 2 2 0 ) +1
                    "Bbm;1" Shape ( _ 0 2 2 1 0 ) +1 |
                "Bb,C7"
                    "Bb;3" Shape ( _ 0 2 2 2 0 ) +1
                    "C7;2" Shape ( _ 3 2 3 1 0 ) |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse 1
                "v1:1" Word [ _ "拦" "路" "雨" "偏" "似" "雪" "花" ] |
                "v1:2" Word [ _ "饮" "泣" "的" "你" "冻"* "吗" ] |
                "v1:3" Word [ "这" "风" "褛" "我" "给" "你" "磨" "到" ] |
                "v1:4" Word [ "有" "襟" "花"** _* ] |
                "v1:5" Word [ _ "连" "调" "了" "职" "也" "不" "怕" ] |
                "v1:6" Word [ _ "怎" "么" "始" "终" "牵"* "挂" ] |
                "v1:7" Word [ "苦" "心" "选" "中" "今" "天" "想" "车" ] |
                "v1:8" Word [ "你" "回" "家"** _* ] |
                "v1:9" Word [ _ "原" "谅" "我" "不" "再" "送" "花" ] |
                "v1:10" Word [ _ "伤" "口" "应" "要" "结"* "疤" ] |
                "v1:11" Word [ "花" "瓣" "铺" "满" "心" "里" "坟" "场" ] |
                "v1:12" Word [ "才" "害" "怕"** _* ] |
                "v1:13" Word [ _ "如" "若" "你" "非" "我" "不" "嫁" ] |
                "v1:14" Word [ _ "彼" "此" "终" "必" "火"* "化" ] |
                "v1:15" Word [ "一" "生" "一" "世" "等" "一" "天" "需" ] |
                "v1:16" Word [ "要" "代" "价"** _* ] |

                // Verse 2
                "v2:1" Word [ _ "情" "人" "节" "不" "要" "说" "穿" ] |
                "v2:2" Word [ _ "只" "敢" "抚" "你" "发"* "端" ] |
                "v2:3" Word [ "这" "种" "姿" "态" "可" "会" "令" "你" ] |
                "v2:4" Word [ "更" "心" "酸"** _* ] |
                "v2:5" Word [ _ "留" "在" "汽" "车" "里" "取" "暖" ] |
                "v2:6" Word [ _ "应" "该" "怎" "么" "规"* "劝" ] |
                "v2:7" Word [ "怎" "么" "可" "以" "将" "手" "腕" "忍" ] |
                "v2:8" Word [ "痛" "划" "损"** _* ] |
                "v2:9" Word [ _ "人" "活" "到" "几" "岁" "算" "短" ] |
                "v2:10" Word [ _ "失" "恋" "只" "有" "更"* "短" ] |
                "v2:11" Word [ "归" "家" "需" "要" "几" "里" "路" "谁" ] |
                "v2:12" Word [ "能" "预" "算"** _* ] |
                "v2:13" Word [ _ "忘" "掉" "我" "跟" "你" "恩" "怨" ] |
                "v2:14" Word [ _ "樱" "花" "开" "了" "几"* "转" ] |
                "v2:15" Word [ "东" "京" "之" "旅" "一" "早" "比" "一" ] |
                "v2:16" Word [ "世" "遥" "远"** _* ] |

                // Chorus (shared across passes)
                "c:1" Word [ _ "谁" "都" "只" "得" "那" "双" "手" ] |
                "c:2" Word [ "靠" "拥" "抱" "亦" "难" "为" "你" "拥" ] |
                "c:3" Word [ "有"* "要" "拥" "有" "必" "先" "懂" ] |
                "c:4" Word [ "失" "去" "怎" "接" "受"** ] |
                "c:5" Word [ _ "曾" "沿" "着" "雪" "路" "浪" "游" ] |
                "c:6" Word [ _ "为" "何" "为" "好" "事" "泪" "流" ] |
                "c:7" Word [ "谁" "能" "凭" "爱" "意" "要" "富" "士" ] |
                "c:8" Word [ "山" "私" "有"** _* ] |
                "c:9" Word [ _ "何" "不" "把" "悲" "哀" "感" "觉" ] |
                "c:10" Word [ "假" "设" "是" "来" "自" "你" "虚" "构" ] |
                "c:11" Word [ "试" "管" "里" "找" "不" "到" "它" "染" ] |
                "c:12" Word [ "污" "眼" "眸"** _* ] |
                "c:13" Word [ _ "前" "尘" "硬" "化" "像" "石" "头" ] |
                "c:14" Word [ "随" "缘" "地" "抛" "下" "便" "逃" "走" ] |
                "c:15" Word [ "我" "绝" "不" "罕" "有" "往" "街" "里" ] |
                "c:16" Word [ "绕" "过" "一" "周" "我" "便" "化" "乌" ] |
                "c:17" Word [ "有"*** ] |

                // Outro
                "o:1" Word [ "你" "还" "嫌" "不" "够" "我" "把" "这" ] |
                "o:2" Word [ "陈" "年" "风" "褛" "送" "赠" "你" "解" ] |
                "o:3" Word [ "咒"*** ] |
            ]}
        ]
        Sections: [
            {verse Verse [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Gm7,C7" | ]
                    guitar [ "Gm7,C7" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "C7" 1 ]
                    guitar [ "C7" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "Gm7,C7" | ]
                    guitar [ "Gm7,C7" | ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Bb,C" | ]
                    guitar [ "Bb,C" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Gm" 1 ]
                    guitar [ "Gm" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Bb,C7" | ]
                    guitar [ "Bb,C7" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C7" 1 ]
                    guitar [ "C7" 1 ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "Bb,C" | ]
                    guitar [ "Bb,C" | ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "Bb,Bbm" | ]
                    guitar [ "Bb,Bbm" | ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:16" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:17" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "o:3" | ]
                }
            ]}
        ]
        Form: verse chorus verse chorus outro
    }
}
