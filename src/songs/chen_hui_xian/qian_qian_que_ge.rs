use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 千千阙歌 (Thousands of Songs) - 陈慧娴 (Priscilla Chan)
// Source: C大调音乐网 C调吉他弹唱谱 (1=C, Capo 0, 4/4) — 52cmajor.com/tab/72415682513727492
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, classic
// Tier 2: Accurate Engraved Songbook (C-shape Capo 0 + Intro/Outro TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "aa8f1be5-28a9-4929-a776-cac882d0083d"
        Meta: C Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "Dm" Chord ( 2: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "G" Chord ( 5: 3 5 )
                $duration = _1_2
                "F,G" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "E7,Am" Chord [ ( 3: 3 5 7- ) ( 6: 3- 5 ) ] |
                "Dm,Em" Chord [ ( 2: 3- 5 ) ( 3: 3- 5 ) ] |
                "Dm,Am" Chord [ ( 2: 3- 5 ) ( 6: 3- 5 ) ] |
                "Dm,F" Chord [ ( 2: 3- 5 ) ( 4: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "F,G"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "E7,Am"
                    "E7;1" Shape ( 0 2 0 1 0 0 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "Dm,Em"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "Dm,Am"
                    "Dm;2" Shape ( _ _ 0 2 3 1 )
                    "Am;2" Shape ( _ 0 2 2 1 0 ) |
                "Dm,F"
                    "Dm;3" Shape ( _ _ 0 2 3 1 )
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1 |
                $duration = _1_16
                "i:0" Pick [ _*** _** 3@0 3@2 2@1 2@3 ] |
                "i:1" Pick [ (5 1 *) 3* 2@3* 1* 1* 3* 2@1 2@3 1@0 1@3 ] |
                "i:2" Pick [ (5@5 1@5 *) 3@5* 1@5* 2@8* 1@5 1@5 3@5* 1@5 1@3 1@0 2@1 ] |
                "i:3" Pick [ (4 1 *) 3* 2* 2* 1@5 1@3 1@1* 3@2* 1@1 1@1 ] |
                "i:4" Pick [ (5 1 *) 3* 2 1@3 1@5 1@1 (5 4 3 2 1 ***) ] |
                "o:4" Pick [ (5 1 *) 3* 2* 1@1 1@0 (5 4 3 2 1 ***) ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (12 bars)
                "v1:1" Word [ "徐"** "徐" "回" "望"** "曾" "属" "于"** ] |
                "v1:2" Word [ "彼"* "此"* "的"* "晚"* "上"*** ] |
                "v1:3" Word [ "红" "红"*+ "仍"* "是" "你"** "赠" "我"* "的"* ] |
                "v1:4" Word [ "心"** "中"* "艳"* "阳"*** ] |
                "v1:5" Word [ "如"** "流" "傻" "泪"** "祈" "望" "可"** ] |
                "v1:6" Word [ "体"* "恤"* "兼"* "见"* "谅"*** ] |
                "v1:7" Word [ "明" "晨"*+ "离"* "别" "你"** "路" "也"* "许"* ] |
                "v1:8" Word [ "孤"** "单"* "得" "漫" "长"*** ] |
                "v1:9" Word [ "一"* "瞬" "间"*+ "太" "多" "东"* "西"* "要"* "讲"* ] |
                "v1:10" Word [ "可"* "惜"* "即"* "将" "在" "各" "一" "方"* "只"* "好"* ] |
                "v1:11" Word [ "深" "深"*+ "把" "这" "刻"** "尽"* "凝"* "望"* ] |
                "v1:12" Word [ _*** _** "来" "日" "纵" "使" ] |

                // Verse 2 (12 bars)
                "v2:1" Word [ "临"** "行" "临" "别"** "才" "顿" "感"** ] |
                "v2:2" Word [ "哀"* "伤"* "的"* "漂"* "亮"*** ] |
                "v2:3" Word [ "原" "来"*+ "全"* "是" "你"** "令" "我"* "的"* ] |
                "v2:4" Word [ "思"** "忆"* "漫"* "长"*** ] |
                "v2:5" Word [ "何"** "年" "何" "月"** "才" "又" "可"** ] |
                "v2:6" Word [ "今"** "宵"* "一"* "样"*** ] |
                "v2:7" Word [ "停" "留"*+ "凝"* "望" "你"** "让" "眼"* "睛"* ] |
                "v2:8" Word [ "讲"** "彼"* "此" "立" "场"*** ] |
                "v2:9" Word [ "当"* "某" "天"*+ "雨" "点" "轻"* "敲"* "你"* "窗"* ] |
                "v2:10" Word [ "当"* "风"* "声"* "吹" "乱" "你" "构" "想"* "可"* "否"* ] |
                "v2:11" Word [ "抽" "空"*+ "想" "这" "张"** "旧"* "模"* "样"* ] |

                // Chorus (8 bars)
                "c:1" Word [ "千"** "千"* "阙" "歌"*+ "飘" "于" "远"* "方"* ] |
                "c:2" Word [ "我"* "路"* "上"*** "来" "日" "纵" "使" ] |
                "c:3" Word [ "千"** "千"* "晚" "星"*+ "亮"* "过"* "今"* ] |
                "c:4" Word [ "晚"* "月"* "亮"*** _* "怎" "都" ] |
                "c:5" Word [ "比"** "不"* "起" "这" "宵"* "美" "丽"*+ "亦" "绝" ] |
                "c:6" Word [ "不" "可" "使" "我" "更"* "欣"* "赏"* "Ah"** "因"* ] |
                "c:7" Word [ "你"** "今"* "晚"* "共"* "我"**+ ] |
                "c1:8" Word [ "唱"*** _*** ] |
                "c2:8" Word [ "唱"*** "Ah"** "怎"* "都"* ] |

                // Coda (4 bars, repeated twice for finale)
                "cd1:2" Word [ "不" "可" "使" "我" "更"* "欣"* "赏"** "因"* "今"* ] |
                "cd2:2" Word [ "不" "清" "今" "晚" "我"* "所"* "想"** "因"* "不"* ] |
                "cd1:3" Word [ "宵"** "的"* "我"* "可"* "共"*+ "你"*+ ] |
                "cd2:3" Word [ "知"** "那"* "天"* "再"* "共"*+ "你"*+ ] |
                "cd1:4" Word [ "唱"*** _** "怎"* "都"* ] |
                "cd2:4" Word [ "唱"*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:0" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:2" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ; "i:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:4" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:5" | @ 1 ; "v2:5" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                } {
                    chord [ "F,G" | ]
                    guitar [ "F,G" | ]
                    lyrics [ "v1:9" | @ 1 ; "v2:9" | @ 2 ]
                } {
                    chord [ "E7,Am" | ]
                    guitar [ "E7,Am" | ]
                    lyrics [ "v1:10" | @ 1 ; "v2:10" | @ 2 ]
                } {
                    chord [ "Dm,Em" | ]
                    guitar [ "Dm,Em" | ]
                    lyrics [ "v1:11" | @ 1 ; "v2:11" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "v1:12" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Dm,Am" | ]
                    guitar [ "Dm,Am" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Dm,Am" | ]
                    guitar [ "Dm,Am" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Dm,F" | ]
                    guitar [ "Dm,F" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "G" 1 @ 1 ; "Em" 1 @ 2 ]
                    guitar [ "G" 1 @ 1 ; "Em" 1 @ 2 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
            {coda Coda [
                {
                    chord [ "Dm,Am" | ]
                    guitar [ "Dm,Am" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "cd1:2" | @ 1 ; "cd2:2" | @ 2 ]
                } {
                    chord [ "Dm,Am" | ]
                    guitar [ "Dm,Am" | ]
                    lyrics [ "cd1:3" | @ 1 ; "cd2:3" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "cd1:4" | @ 1 ; "cd2:4" | @ 2 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "i:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:2" | ]
                } {
                    chord [ "Dm,F" | ]
                    guitar [ "Dm,F" | ; "i:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "o:4" | ]
                }
            ]}
        ]
        Form: intro verse chorus verse chorus coda coda outro
    }
}
