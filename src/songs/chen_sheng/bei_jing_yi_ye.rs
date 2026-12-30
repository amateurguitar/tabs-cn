use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 北京一夜 (One Night in Beijing) - 陈升 & 刘佳慧 (Bobby Chen & Liu Jiahui)
// Source: 枫儿乐谱/歌谱简谱网 1=C 完整简谱 (jianpu.cn/pu/25/250536.htm) + 吉他屋 C调编配 (jita5.cc/jingxuan/4931.html)
// Lang: CN
// Status: playtest
// Tags: rock, folk, classic, duet
// Tier 2: Accurate Engraved Songbook (C-key Capo 0 + Pentatonic Intro Melody TAB + 3-pass layered Chorus/Verse)
pub fn new_tab() -> Tab {
    tab! {
        "bf7a2001-f16d-4284-8b74-5e98e8ddd2e5"
        Meta: C Major 4 _4 100
        Tracks: [
            {chord Chord [
                $duration = _1
                "C" Chord ( 1: 3 5 )
                "Am" Chord ( 6: 3- 5 )
                "Em" Chord ( 3: 3- 5 )
                "F" Chord ( 4: 3 5 )
                "G" Chord ( 5: 3 5 )
                $duration = _1_2
                "Am,F" Chord [ ( 6: 3- 5 ) ( 4: 3 5 ) ] |
                "Am,Em" Chord [ ( 6: 3- 5 ) ( 3: 3- 5 ) ] |
                "G,Am" Chord [ ( 5: 3 5 ) ( 6: 3- 5 ) ] |
                "G,C" Chord [ ( 5: 3 5 ) ( 1: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "C" Shape ( _ 3 2 0 1 0 )
                "Am" Shape ( _ 0 2 2 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "Am,F"
                    "Am;1" Shape ( _ 0 2 2 1 0 )
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1 |
                "Am,Em"
                    "Am;2" Shape ( _ 0 2 2 1 0 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "G,Am"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Am;3" Shape ( _ 0 2 2 1 0 ) |
                "G,C"
                    "G;2" Shape ( 3 2 0 0 0 3 )
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_16
                // Signature pentatonic Intro melody TAB (8 bars)
                "i:1" Pick [ 2@3*** 2@3** 1@0* 1@3 2@3 ] |
                "i:2" Pick [ 2@3*** 2@3** 1@0* 1@3* ] |
                "i:3" Pick [ 2@0**+ 3@2* 3@2**+ 3@2 2@1 ] |
                "i:4" Pick [ 2@3* 2@3 2@1 2@3* 1@0* 3@2* 3@0* 2@1* 3@2* ] |
                "i:5" Pick [ 3@0*** 3@0** 3@2* 3@0* ] |
                "i:6" Pick [ 4@0*** 4@0** 4@2* 3@0* ] |
                "i:7" Pick [ 2@1* 3@2* 3@0* 3@2 4@2 4@2* 3@0* 4@0* 5@3 5@0 ] |
                "i:8" Pick [ 4@0* 4@0* 4@0* 4@2 3@0 3@0*** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Peking Opera Opening (女声花旦, 8 bars)
                "op:1" Word [ _* "不"* "想"* "再"* "问"* "你"* _*+ "你" ] |
                "op:2" Word [ "到"* "底"* "在"* "何"* "方"*** ] |
                "op:3" Word [ _* "不"* "想"* "再"* "思"* "量"* _*+ "你" ] |
                "op:4" Word [ "能"* "否"* "归"* "来"* "么"*** ] |
                "op:5" Word [ _* "想"* "着"* "你"* "的"* "心"** _* ] |
                "op:6" Word [ "想"* "着"* "你"* "的"* "脸"*** ] |
                "op:7" Word [ _* "想"* "捧"* "在"* "胸"* "口"** _* ] |
                "op:8" Word [ "能"* "不"* "放"* "就"* "不"* "放"**+ ] |

                // Main Chorus + Verse Cycle (16 bars, 3 passes: 百花深处 / 北方的狼族 / 地安门)
                "c1:1" Word [ "One"** "Night"* "in"* "Bei-"* "jing"* _* "我"* ] |
                "c2:1" Word [ "One"** "Night"* "in"* "Bei-"* "jing"* "你"* "可"* ] |
                "c1:2" Word [ "留"* "下"* "许"* "多"* "情"*** ] |
                "c2:2" Word [ "别"* "喝"* "太"* "多"* "酒"*** ] |
                "c1:3" Word [ _* "不"* "管" "你" "爱"* "与" "不" "爱"* "都" "是" "历" "史" ] |
                "c3:3" Word [ _* "不"* "敢" "在" "午"* "夜" "问" "路"* "怕" "触" "动" "了" ] |
                "c1:4" Word [ "的"* "尘"* "埃"** _*** ] |
                "c3:4" Word [ "伤"* "心"* "的"** "魂"*** ] |

                "c:5" Word [ "One"** "Night"* "in"* "Bei-"* "jing"* _* "我"* ] |
                "c:6" Word [ "留"* "下"* "许"* "多"* "情"*** ] |
                "c1:7" Word [ _* "不"* "敢" "在" "午"* "夜" "问" "路"* "怕" "走" "到" "了" ] |
                "c2:7" Word [ _* "把" "酒" "高" "歌" "的"* "男"* "儿"* "是"* "北"* ] |
                "c1:8" Word [ "百"* "花"* "深"* "处"** _* "人"* "说"* ] |
                "c2:8" Word [ "方"* "的"* "狼"* "族"** _* "人"* "说"* ] |
                "c3:8" Word [ "地"* "安"* "门"** _* _* "人"* "说"* ] |

                "c1:9" Word [ "百"** "花"** "的"** "深"* "处"* ] |
                "c2:9" Word [ "北"** "方"** "的"** "狼"* "族"* ] |
                "c3:9" Word [ "地"** "安"** "门"** "里"* "面"* ] |
                "c1:10" Word [ "住"*** "着"** "老"* "情"* ] |
                "c2:10" Word [ "会"*** "在"** "寒"* "风"* ] |
                "c3:10" Word [ "有"*** "位"** "老"* "妇"* ] |
                "c1:11" Word [ "人"** "缝"** "着"** "绣"* "花"* ] |
                "c2:11" Word [ "起"** "站"** "在"** "城"* "门"* ] |
                "c3:11" Word [ "人"** "犹"** "在"** "痴"* "痴"* ] |
                "c1:12" Word [ "鞋"*** _** "面"* "容"* ] |
                "c2:12" Word [ "外"*** _** "穿"* "着"* ] |
                "c3:12" Word [ "等"*** _** "面"* "容"* ] |
                "c1:13" Word [ "安"** "详"** "的"** "老"* "人"* ] |
                "c2:13" Word [ "腐"** "锈"** "的"** "铁"* "衣"* ] |
                "c1:14" Word [ "依"** "旧"** "等"** "着"* "那"* ] |
                "c2:14" Word [ "呼"** "唤"** "城"** "门"* "开"* ] |
                "c1:15" Word [ "出"** "征"** "的"** "归"* "人"* ] |
                "c2:15" Word [ "眼"** "中"** "含"** "着"** ] |
                "c1:16" Word [ _*** _*** ] |
                "c2:16" Word [ "泪"*** _*** ] |

                // Bridge (京剧高腔段, 8 bars)
                "b:1" Word [ "呜"*** _*** ] |
                "b:2" Word [ _* "我"* "已"* "等"* "待"* "千"** "年"* ] |
                "b:3" Word [ "为"* "何"* "城"** "门"* "还"* "不"** ] |
                "b:4" Word [ "开"*** _*** ] |
                "b:5" Word [ "呜"*** _*** ] |
                "b:6" Word [ _* "我"* "已"* "等"* "待"* "了"* "千"* "年"* ] |
                "b:7" Word [ "为"* "何"* "良"** "人"* "不"* "回"** ] |
                "b:8" Word [ "来"*** _*** ] |

                // Final Chorus & Outro (12 bars)
                "o:1" Word [ "One"** "Night"* "in"* "Bei-"* "jing"* "你"* "可"* ] |
                "o:2" Word [ "别"* "喝"* "太"* "多"* "酒"*** ] |
                "o:3" Word [ _* "走"* "在" "地" "安"* "门" "外" "没"* "有" "人" "不" "动" ] |
                "o:4" Word [ "真"* "情"**+ _*** ] |
                "o:5" Word [ "One"** "Night"* "in"* "Bei-"* "jing"* "你"* "会"* ] |
                "o:6" Word [ "留"* "下"* "许"* "多"* "情"*** ] |
                "o:7" Word [ _* "不"* "要" "在" "午"* "夜" "问" "路"* "怕" "触" "动" "了" ] |
                "o:8" Word [ "伤"* "心"* "的"** "魂"*** ] |
                "o:9" Word [ "One"** "Night"* "in"* "Bei-"* "jing"**+ ] |
                "o:10" Word [ "One"** "Night"* "in"* "Bei-"* "jing"**+ ] |
                "o:11" Word [ "能"* "不"* "放"* "就"* "不"** "放"** ] |
                "o:12" Word [ _*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:4" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "i:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "i:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:8" | ]
                }
            ]}
            {opera Opera [
                {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "op:1" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "op:2" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "op:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "op:4" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "op:5" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "op:6" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "op:7" | ]
                } {
                    chord [ "G,Am" | ]
                    guitar [ "G,Am" | ]
                    lyrics [ "op:8" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c1:1" | @ 1 3 ; "c2:1" | @ 2 ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "c1:2" | @ 1 3 ; "c2:2" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c1:3" | @ 1 2 ; "c3:3" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:4" | @ 1 2 ; "c3:4" | @ 3 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c1:7" | @ 1 3 ; "c2:7" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ; "c3:8" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c1:9" | @ 1 ; "c2:9" | @ 2 ; "c3:9" | @ 3 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:10" | @ 1 ; "c2:10" | @ 2 ; "c3:10" | @ 3 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c1:11" | @ 1 ; "c2:11" | @ 2 ; "c3:11" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:12" | @ 1 ; "c2:12" | @ 2 ; "c3:12" | @ 3 ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c1:13" | @ 1 3 ; "c2:13" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:14" | @ 1 3 ; "c2:14" | @ 2 ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c1:15" | @ 1 3 ; "c2:15" | @ 2 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:16" | @ 1 3 ; "c2:16" | @ 2 ]
                }
            ]}
            {bridge Bridge [
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "b:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "b:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:4" | ]
                } {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "b:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "b:6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "b:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "Am,Em" | ]
                    guitar [ "Am,Em" | ]
                    lyrics [ "o:6" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "o:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:8" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "o:9" | ]
                } {
                    chord [ "G,C" | ]
                    guitar [ "G,C" | ]
                    lyrics [ "o:10" | ]
                } {
                    chord [ "Am,F" | ]
                    guitar [ "Am,F" | ]
                    lyrics [ "o:11" | ]
                } {
                    chord [ "G,Am" | ]
                    guitar [ "G,Am" | ]
                    lyrics [ "o:12" | ]
                }
            ]}
        ]
        Form: intro opera chorus chorus bridge chorus outro
    }
}
