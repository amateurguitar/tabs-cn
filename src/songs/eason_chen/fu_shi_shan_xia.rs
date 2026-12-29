use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 富士山下 (Under Mount Fuji) - 陈奕迅 (Eason Chen)
// Source: 吉他专家 第四季 C调指法弹唱谱 (1=F, Capo 5, 4/4) — 2qupu.com/24120
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, eason
// Tier 2: Accurate Engraved Songbook (C-shape Capo 5 + Intro TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "d18a6c4e-9b23-4f71-8e50-3c9a2d7b4e16"
        Meta: C Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "G/B" Chord ( 5: 3 5 /3 )
                "Am7" Chord ( 6: 3- 5 7- )
                "Em" Chord ( 3: 3- 5 )
                "Fmaj7" Chord ( 4: 3 5 7 )
                "Dm7" Chord ( 2: 3- 5 7- )
                "G" Chord ( 5: 3 5 )
                "D7" Chord ( 2: 3 5 7- )
                "D7/#F" Chord ( 2: 3 5 7- /3 )
                $duration = _1_2
                "C,G/B" Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ] |
                "Am7,Em" Chord [ ( 6: 3- 5 7- ) ( 3: 3- 5 ) ] |
                "Fmaj7,C" Chord [ ( 4: 3 5 7 ) ( 1: 3 5 ) ] |
                "Dm7,G" Chord [ ( 2: 3- 5 7- ) ( 5: 3 5 ) ] |
                "Fmaj7,G" Chord [ ( 4: 3 5 7 ) ( 5: 3 5 ) ] |
                "C,G" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard capo: 5
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "G/B" Shape ( _ 2 0 0 3 0 )
                "Am7" Shape ( _ 0 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Fmaj7" Shape ( _ _ 3 2 1 0 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                "G" Shape ( 3 2 0 0 0 3 )
                "D7" Shape ( _ _ 0 2 1 2 )
                "D7/#F" Shape ( 2 _ 0 2 1 2 )
                $duration = _1_2
                "C,G/B"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "G/B;1" Shape ( _ 2 0 0 3 0 ) |
                "Am7,Em"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Fmaj7,C"
                    "Fmaj7;1" Shape ( _ _ 3 2 1 0 )
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                "Dm7,G"
                    "Dm7;1" Shape ( _ _ 0 2 1 1 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "Fmaj7,G"
                    "Fmaj7;2" Shape ( _ _ 3 2 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "C,G"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "G;3" Shape ( 3 2 0 0 0 3 ) |
                $duration = _1_16
                "i:1" Pick [ 5 4 3 2 1 2 3 4 5 4 3 2 1 2 3 4 ] |
                "i:2" Pick [ 5 4 3 2 1 2 3 4 6 4 3 2 1 2 3 4 ] |
                "i:3" Pick [ 4 3 2 3 1 3 2 3 5 4 3 2 1 2 3 4 ] |
                "i:4" Pick [ 4 3 2 1 2 3 2 3 6* 3* 2* 3* ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Intro bar 4 pickup -> Verse 1
                "i:4" Word [ _*** _*+ "拦" "路" "雨" "偏" "似" ] |

                // Verse 1 (exact barlines & pickups from engraved C-shape Capo 5 sheet)
                "v1:1" Word [ "雪"* "花"* "饮"** "泣"* "的"* "你"* _* ] |
                "v1:2" Word [ "冻"* "吗"* "这"** "风"* "褛"* "我"* _* ] |
                "v1:3" Word [ "给"* "你"* "磨"** "到"* "有"* "襟"** ] |
                "v1:4" Word [ "花"**+ _* "连"* "调" "了" "职" "也" _* ] |
                "v1:5" Word [ "不"* "怕"* "怎"** "么"* "始"* "终"** ] |
                "v1:6" Word [ "牵"* "挂"* "苦"** "心"* "选"* "中"** ] |
                "v1:7" Word [ "今"* "天"* "想"** "车"* "你"* "回"** ] |
                "v1:8" Word [ "家"**+ _* "原"* "谅" "我" "不" "再" _* ] |
                "v1:9" Word [ "送"* "花"* "伤"** "口"* "应"* "要"** ] |
                "v1:10" Word [ "结"* "疤"* "花"** "瓣"* "铺"* "满"** ] |
                "v1:11" Word [ "心"* "里"* "坟"** "场"* "才"* "害"** ] |
                "v1:12" Word [ "怕"**+ _* "如"* "若" "你" "非" "我" _* ] |
                "v1:13" Word [ "不"* "嫁"* "彼"** "此"* "终"* "必"** ] |
                "v1:14" Word [ "火"* "化"* "一"** "生"* "一"* "世"** ] |
                "v1:15" Word [ "等"* "一"* "天"** "需"* "要"* "代"** ] |
                "v1:16" Word [ "价"**+ _* "谁"* "都" "只" "得" "那" _* ] |

                // Verse 2 (identical rhythmic alignment, 2nd verse lyrics)
                "v2:1" Word [ "说"* "穿"* "只"** "敢"* "抚"* "你"* _* ] |
                "v2:2" Word [ "发"* "端"* "这"** "种"* "姿"* "态"* _* ] |
                "v2:3" Word [ "可"* "会"* "令"** "你"* "更"* "心"** ] |
                "v2:4" Word [ "酸"**+ _* "留"* "在" "汽" "车" "里" _* ] |
                "v2:5" Word [ "取"* "暖"* "应"** "该"* "怎"* "么"** ] |
                "v2:6" Word [ "规"* "劝"* "怎"** "么"* "可"* "以"** ] |
                "v2:7" Word [ "将"* "手"* "腕"** "忍"* "痛"* "划"** ] |
                "v2:8" Word [ "损"**+ _* "人"* "活" "到" "几" "岁" _* ] |
                "v2:9" Word [ "算"* "短"* "失"** "恋"* "只"* "有"** ] |
                "v2:10" Word [ "更"* "短"* "归"** "家"* "需"* "要"** ] |
                "v2:11" Word [ "几"* "里"* "路"** "谁"* "能"* "预"** ] |
                "v2:12" Word [ "算"**+ _* "忘"* "掉" "我" "跟" "你" _* ] |
                "v2:13" Word [ "恩"* "怨"* "樱"** "花"* "开"* "了"** ] |
                "v2:14" Word [ "几"* "转"* "东"** "京"* "之"* "旅"** ] |
                "v2:15" Word [ "一"* "早"* "比"** "一"* "世"* "遥"** ] |
                "v2:16" Word [ "远"**+ _* "谁"* "都" "只" "得" "那" _* ] |

                // Chorus (15 shared bars + bar 16 volta 1 pickup -> Verse 2 / volta 2 pickup -> Outro)
                "c:1" Word [ "双"* "手"* "靠"* "拥"* "抱"* "亦"* "难"** ] |
                "c:2" Word [ "任"* "你" "拥" "有"* _* "要" "拥" "有"* _** ] |
                "c:3" Word [ "必"* "先"* "懂"** "失"* "去"* "怎"** ] |
                "c:4" Word [ "接"* "受"**+ _*+ "曾" "沿" "着" _* ] |
                "c:5" Word [ "雪"* "路" "浪" "游"* _* "为" "何" "为"* _** ] |
                "c:6" Word [ "好"* "事" "泪" "流"* _* "谁" "能" "凭"* _** ] |
                "c:7" Word [ "爱"* "意"* "要"** "富"* "士"* "山"** ] |
                "c:8" Word [ "私"** "有"** _*+ "何" "不" "把" _* ] |
                "c:9" Word [ "悲"* "哀" "感" "觉"* _* "假" "设" "是" "来" _** ] |
                "c:10" Word [ "自"* "你" "虚" "构"* _* "试" "管" "里"* _** ] |
                "c:11" Word [ "找"* "不"* "到"** "它"* "染"* "污"** ] |
                "c:12" Word [ "眼"* "眸"**+ _*+ "前" "尘" "硬" _* ] |
                "c:13" Word [ "化"* "像" "石" "头"* _* "随" "缘" "地"* _** ] |
                "c:14" Word [ "抛" "下" "便" "逃" "走"** _** "我" "绝" "不" _ ] |
                "c:15" Word [ "罕" "有" "往" "街" "里" "绕" "过" "一" "周" "我" "便" "化" "乌"* _* ] |
                "c1:16" Word [ "有"*** _*+ "情" "人" "节" "不" "要" ] |
                "c2:16" Word [ "有"*** _** _ "你" "还" "嫌" ] |

                // Outro (2 bars after Chorus 2)
                "o:1" Word [ "不" "够" "我" "把" "这" "陈" "年" "风" "褛" "送" "赠" "你" "解"* _* ] |
                "o:2" Word [ "咒"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C,G/B" | ]
                    guitar [ "C,G/B" | ; "i:1" | ]
                } {
                    chord [ "Am7,Em" | ]
                    guitar [ "Am7,Em" | ; "i:2" | ]
                } {
                    chord [ "Fmaj7,C" | ]
                    guitar [ "Fmaj7,C" | ; "i:3" | ]
                } {
                    chord [ "Dm7,G" | ]
                    guitar [ "Dm7,G" | ; "i:4" | ]
                    lyrics [ "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "Fmaj7" 1 ]
                    guitar [ "Fmaj7" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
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
                    chord [ "G/B" 1 ]
                    guitar [ "G/B" 1 ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:12" | @ 1 ; "v2:12" | @ 2 ]
                } {
                    chord [ "Fmaj7" 1 ]
                    guitar [ "Fmaj7" 1 ]
                    lyrics [ "v1:13" | @ 1 ; "v2:13" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:14" | @ 1 ; "v2:14" | @ 2 ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "v1:15" | @ 1 ; "v2:15" | @ 2 ]
                } {
                    chord [ "C,G/B" | ]
                    guitar [ "C,G/B" | ]
                    lyrics [ "v1:16" | @ 1 ; "v2:16" | @ 2 ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Fmaj7,G" | ]
                    guitar [ "Fmaj7,G" | ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "C,G/B" | ]
                    guitar [ "C,G/B" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "D7/#F" 1 ]
                    guitar [ "D7/#F" 1 ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "Fmaj7,G" | ]
                    guitar [ "Fmaj7,G" | ]
                    lyrics [ "c:8" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:9" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:10" | ]
                } {
                    chord [ "Fmaj7,G" | ]
                    guitar [ "Fmaj7,G" | ]
                    lyrics [ "c:11" | ]
                } {
                    chord [ "C,G/B" | ]
                    guitar [ "C,G/B" | ]
                    lyrics [ "c:12" | ]
                } {
                    chord [ "Am7" 1 ]
                    guitar [ "Am7" 1 ]
                    lyrics [ "c:13" | ]
                } {
                    chord [ "D7" 1 ]
                    guitar [ "D7" 1 ]
                    lyrics [ "c:14" | ]
                } {
                    chord [ "Fmaj7,G" | ]
                    guitar [ "Fmaj7,G" | ]
                    lyrics [ "c:15" | ]
                } {
                    chord [ "C,G" | ]
                    guitar [ "C,G" | ]
                    lyrics [ "c1:16" | @ 1 ; "c2:16" | @ 2 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Fmaj7,G" | ]
                    guitar [ "Fmaj7,G" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:2" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus outro
    }
}
