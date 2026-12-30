use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 20岁的眼泪 (Tears of 20 Years Old) - 陈升 (Bobby Chen)
// Source: 二十岁的眼泪 C调弹唱谱 (1=C / A Minor, 4/4, BPM 84) — guitarworld.com.cn/pu/q7464 (编配: 许榕) & yipuku.com/jingdianjitapu/202301/18-257667.html
// Lang: CN
// Status: playtest
// Tags: mandopop, folk, ballad, taiwan
// Tier 2: Accurate Songbook (C-shape Capo 0 + 8-bar acoustic Intro TAB + exact barlines & pickups)
pub fn new_tab() -> Tab {
    tab! {
        "1d808229-4262-4a26-b6b4-df7dbb2855b5"
        Meta: C Major 4 _4 84
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Dm" Chord ( 2: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "Em7" Chord ( 3: 3- 5 7- )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "Am7/G" Chord ( 6: 3- 5 7- /7- )
                $duration = _1_2
                "Dm,G" Chord [ ( 2: 3- 5 ) ( 5: 3 5 ) ] |
                "Em,F" Chord [ ( 3: 3- 5 ) ( 4: 3 5 ) ] |
                "Em,Am" Chord [ ( 3: 3- 5 ) ( 6: 3- 5 ) ] |
                "G,Em" Chord [ ( 5: 3 5 ) ( 3: 3- 5 ) ] |
                "Am,G" Chord [ ( 6: 3- 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Dm" Shape ( _ _ 0 2 3 1 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "Em7" Shape ( 0 2 0 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Am7/G" Shape ( 3 0 2 0 1 0 )
                $duration = _1_2
                "Dm,G"
                    "Dm;1" Shape ( _ _ 0 2 3 1 )
                    "G;1" Shape ( 3 2 0 0 0 3 ) |
                "Em,F"
                    "Em;1" Shape ( 0 2 2 0 0 0 )
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1 |
                "Em,Am"
                    "Em;2" Shape ( 0 2 2 0 0 0 )
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "G,Em"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "Em;3" Shape ( 0 2 2 0 0 0 ) |
                "Am,G"
                    "Am;2" Shape ( _ 0 2 2 1 0 )
                    "G;3" Shape ( 3 2 0 0 0 3 ) |
                $duration = _1_8
                // Signature 8-bar acoustic intro melody (G - G - F - G x2)
                "i:1" Pick [ (6@3 2@0) 1@3 1@3 2@0 1@3 2@0 1@3 2@0 ] |
                "i:2" Pick [ (6@3 1@3) 2@0 1@3 2@0 2@0* 2@0* ] |
                "i:3" Pick [ (6 2 1) 3 2 3 1 3 2 3 ] |
                "i:4" Pick [ (6 2 1) 3 2 3 1 3 2 3 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Verse A (@ 1 & @ 2)
                "va1:1" Word [ _ "二" "十" "岁" "的"* "烛" "光" ] |
                "va1:2" Word [ "映" "在" "你" "柔" "美" "的" "脸"* ] |
                "va1:3" Word [ "上"*** ] |
                "va1:4" Word [ _ "骄" "傲" "的" "男" "人"* "哪" ] |
                "va1:5" Word [ "开" "始" "了" "流" "浪" "的"* "旅" ] |
                "va1:6" Word [ "程"*** ] |
                "va1:7" Word [ "也" "许" "路" "上" "偶" "尔" "会" "有" ] |
                "va1:8" Word [ "风"*** ] |
                "va1:9" Word [ "风" "里" "依" "然" "有" "我" "们" "的" ] |
                "va1:10" Word [ "歌"*** ] |

                "va2:1" Word [ _ "二" "十" "岁" "的"* "火" "光" ] |
                "va2:2" Word [ "映" "在" "你" "坚" "定" "的" "脸"* ] |
                "va2:3" Word [ "上"*** ] |
                "va2:4" Word [ _ "泪" "干" "的" "男" "人"* "哪" ] |
                "va2:5" Word [ "开" "始" "了" "流" "浪" "的"* "旅" ] |
                "va2:6" Word [ "程"*** ] |
                "va2:7" Word [ "也" "许" "路" "上" "偶" "尔" "会"* ] |
                "va2:8" Word [ "寂"* "寞"**+ ] |
                "va2:9" Word [ "温" "柔" "男" "人" "用" "它" "来" "写" ] |
                "va2:10" Word [ "歌"**+ _ "是" ] |

                // Verse B (Pre-Chorus)
                "vb:1" Word [ "二" "十" "岁" "的" "男" "人" "就" "不" ] |
                "vb:2" Word [ "再"* "哭"* "泣"* _ "因" ] |
                "vb:3" Word [ "为" "我" "们" "再" "找" "不" "到" "原" ] |
                "vb:4" Word [ "因"**+ _ "是" ] |
                "vb:5" Word [ "二" "十" "岁" "的" "男" "人" "就" "要" ] |
                "vb:6" Word [ "会"* "离"* "开"* _ "能" ] |
                "vb:7" Word [ "够" "离" "开" "所" "有" "柔" "情" "的" ] |
                "vb:8" Word [ "牵"* "绊"** _ "是" ] |
                "vb:9" Word [ "二" "十" "岁" "的" "男" "人" "就" "不" ] |
                "vb:10" Word [ "该"* "哭"* "泣"* _ "因" ] |
                "vb:11" Word [ "为" "我" "们" "的" "梦" "想" "在"* ] |
                "vb:12" Word [ "他"* "方"** _ "到" ] |
                "vb:13" Word [ "四" "十" "岁" "的" "时" "候" "我" "们" ] |
                "vb:14" Word [ "再"* "相"* "逢"* "笑" "说" ] |
                "vb:15" Word [ "多" "年" "来"* "无" "泪" "的" "伤" ] |
                "vb:16" Word [ "痛"*** ] |

                // Chorus (shared across passes 1 & 2)
                "c:1" Word [ _* "没" "有" "哭"** ] |
                "c:2" Word [ "只" "有" "笑"*+ _ "笑" "你" ] |
                "c:3" Word [ "当"* "年"* "的"* "荒"* ] |
                "c:4" Word [ "谬"*** ] |
                "c:5" Word [ "没" "有" "哭"* "只" "有" "笑"* ] |
                "c:6" Word [ _** "笑"* "我"* ] |
                "c:7" Word [ "一" "个" "人"* "走" "出" "风"* ] |
                "c1:8" Word [ "中"**+ _ "是" ] |
                "c2:8" Word [ "中"*** ] |

                // Verse C (Bridge verse after Chorus 1)
                "vc:1" Word [ "二" "十" "岁" "的" "男" "人" "就" "不" ] |
                "vc:2" Word [ "再"* "哭"* "泣"* _ "让" ] |
                "vc:3" Word [ "我" "们" "彼" "此" "就" "这" "样"* ] |
                "vc:4" Word [ "约"* "定"** _ "到" ] |
                "vc:5" Word [ "四" "十" "岁" "的" "时" "候" "我" "们" ] |
                "vc:6" Word [ "再"* "相"* "逢"* "笑" "说" ] |
                "vc:7" Word [ "风" "花" "雪"* "月" "算" "什"* ] |
                "vc:8" Word [ "么"*** ] |

                // Outro
                "o:1" Word [ _* "没" "有" "哭"** ] |
                "o:2" Word [ "只" "有" "笑"*+ _ "笑" "你" ] |
                "o:3" Word [ "当"* "年"* "留"* "不"* ] |
                "o:4" Word [ "住"*** ] |
                "o:5" Word [ "留" "不" "住"* "就" "罢" "了"* ] |
                "o:6" Word [ _** "男"* "人"* ] |
                "o:7" Word [ "的" "心" "其" "实" "也"* "会"* ] |
                "o:8" Word [ "痛"*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:4" | ]
                }
            ]}
            {verse VerseA [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "va1:1" | @ 1 ; "va2:1" | @ 2 ]
                } {
                    chord [ "Am7/G" 1 ]
                    guitar [ "Am7/G" 1 ]
                    lyrics [ "va1:2" | @ 1 ; "va2:2" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "va1:3" | @ 1 ; "va2:3" | @ 2 ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "va1:4" | @ 1 ; "va2:4" | @ 2 ]
                } {
                    chord [ "Em7" 1 ]
                    guitar [ "Em7" 1 ]
                    lyrics [ "va1:5" | @ 1 ; "va2:5" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "va1:6" | @ 1 ; "va2:6" | @ 2 ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "va1:7" | @ 1 ; "va2:7" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "va1:8" | @ 1 ; "va2:8" | @ 2 ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "va1:9" | @ 1 ; "va2:9" | @ 2 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "va1:10" | @ 1 ; "va2:10" | @ 2 ]
                }
            ]}
            {verse_b VerseB [
                {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vb:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb:2" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vb:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb:4" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vb:5" | ]
                } {
                    chord [ "Em,F" | ]
                    guitar [ "Em,F" | ]
                    lyrics [ "vb:6" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "vb:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "vb:8" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vb:9" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb:10" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "vb:11" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vb:12" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vb:13" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "vb:14" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "vb:15" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "vb:16" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ]
                }
            ]}
            {verse_c VerseC [
                {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vc:1" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vc:2" | ]
                } {
                    chord [ "Am,G" | ]
                    guitar [ "Am,G" | ]
                    lyrics [ "vc:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "vc:4" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "vc:5" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "vc:6" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "vc:7" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "vc:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "Dm" 1 ]
                    guitar [ "Dm" 1 ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "Em,Am" | ]
                    guitar [ "Em,Am" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "o:6" | ]
                } {
                    chord [ "Dm,G" | ]
                    guitar [ "Dm,G" | ]
                    lyrics [ "o:7" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:8" | ]
                }
            ]}
        ]
        Form: intro verse verse verse_b chorus verse_c chorus outro
    }
}
