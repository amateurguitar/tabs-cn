use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 那年我们十九岁 (When We Were Nineteen) - 马兆骏 (Ma Zhaojun)
// Source: 吉他世界网 G调弹唱谱 p.1 (许榕编配, guitarworld.com.cn/pu/q5910, 1=G, Capo 0, 4/4) + 歌谱简谱网完整简谱 (jianpu.cn/pu/41/416094.htm, 曲水悠悠, BPM=90)
// Lang: CN
// Status: playtest
// Tags: folk, taiwan, classic
// Tier 2: Accurate Engraved Songbook (G Major Capo 0 + 8-bar Intro TAB + exact 简谱 barlines, pickups & Coda)
pub fn new_tab() -> Tab {
    tab! {
        "7e3b9c42-1a6d-4f80-b5e2-8c4d1a9f6e30"
        Meta: G Major 4 _4 90
        Tracks: [
            {chord Chord [
                $duration = _1
                "G" Chord ( 1: 3 5 )
                "C/G" Chord ( 4: 3 5 /5 )
                "Em" Chord ( 6: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "D" Chord ( 5: 3 5 )
                $duration = _1_2
                "G,Bm7" Chord [ ( 1: 3 5 ) ( 3: 3- 5 7- ) ] |
                "C,D7" Chord [ ( 4: 3 5 ) ( 5: 3 5 7- ) ] |
                "C,D" Chord [ ( 4: 3 5 ) ( 5: 3 5 ) ] |
                "Am7,A7/#C" Chord [ ( 2: 3- 5 7- ) ( 2: 3 5 7- /3 ) ] |
                "C,G" Chord [ ( 4: 3 5 ) ( 1: 3 5 ) ] |
                "G,Em" Chord [ ( 1: 3 5 ) ( 6: 3- 5 ) ] |
                "G,D/#F,Em"
                    $duration = _1_4
                    Chord [ ( 1: 3 5 ) ( 5: 3 5 /3 ) ]
                    $duration = _1_2
                    Chord ( 6: 3- 5 ) |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "G" Shape ( 3 2 0 0 0 3 )
                "C/G" Shape ( 3 3 2 0 1 0 )
                "Em" Shape ( 0 2 2 0 0 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "D" Shape ( _ _ 0 2 3 2 )
                $duration = _1_2
                "G,Bm7"
                    "G;1" Shape ( 3 2 0 0 0 3 )
                    "Bm7;1" Shape ( _ 0 2 0 1 0 ) +2 |
                "C,D7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "D7;1" Shape ( _ _ 0 2 1 2 ) |
                "C,D"
                    "C;2" Shape ( _ 3 2 0 1 0 )
                    "D;1" Shape ( _ _ 0 2 3 2 ) |
                "Am7,A7/#C"
                    "Am7;1" Shape ( _ 0 2 0 1 0 )
                    "A7/#C;1" Shape ( _ 4 2 0 2 0 ) |
                "C,G"
                    "C;3" Shape ( _ 3 2 0 1 0 )
                    "G;2" Shape ( 3 2 0 0 0 3 ) |
                "G,Em"
                    "G;3" Shape ( 3 2 0 0 0 3 )
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |
                "G,D/#F,Em"
                    $duration = _1_4
                    "G;4" Shape ( 3 2 0 0 0 3 )
                    "D/#F;1" Shape ( 2 _ 0 2 3 2 )
                    $duration = _1_2
                    "Em;2" Shape ( 0 2 2 0 0 0 ) |
                $duration = _1_16
                // Signature 8-bar Intro TAB (许榕编配, guitarworld.com.cn/pu/q5910 p.1)
                "i:1" Pick [ 6@3** 3@2* 2@3**+ _** ] |
                "i:2" Pick [ (6@3 2@1 1@1 **) 1@0* 2@1** 3@2* 4@3** ] |
                "i:3" Pick [ (6@3 4@0 2@1 1@0 ***) (4@0 2@1 1@0 *) 2@1 2@3 1@0* 1@2* ] |
                "i:4" Pick [ (4@0 3@5 2@5 1@3 *) 3@5* (2@5 1@3 *) 3@5* (4@0 3@7 2@7 1@5 **) _** ] |
                "i:5" Pick [ 6@3** 3@2* 2@3** 3@2* 3@2* 2@3* ] |
                "i:6" Pick [ (6@3 1@1 **) 2@1** 3@2** 4@3** ] |
                "i:7" Pick [ (6@3 4@0 2@1 1@0 **) 1@3** 1@0** 2@1** ] |
                "i:8" Pick [ (4@0 2@3 1@3 *) 3@2* (2@3 1@3 *) 3@2* (4@0 3@2 2@3 1@5 **) _** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse 1 (exact 简谱 barlines from jianpu.cn/pu/41/416094.htm)
                "v1:1" Word [ "那"* "一" "段" "骑"* "机"* "车"** "的"** ] |
                "v1:2" Word [ "往"** "事"*** _** ] |
                "v1:3" Word [ "享"* "受" "速" "度"** "享"* "受"* "着"* "友"* ] |
                "v1:4" Word [ "情"*** _*** ] |
                "v1:5" Word [ "享" "受" "创"* "作"* "享"* "受"*+ "共" "同"** ] |
                "v1:6" Word [ "的"** "未"** "来"*** ] |
                "v1:7" Word [ "生"* "活"* "是"** "如"* "此"** "地"* ] |
                "v1:8" Word [ "自"** "由"*** _** ] |

                // Verse 2 (bar 8 ends with pickup "你还" -> Pre-Chorus)
                "v2:1" Word [ "那"* "一" "段" "骑"* "机"* "车"** "的"** ] |
                "v2:2" Word [ "往"** "事"*** _** ] |
                "v2:3" Word [ "随"* "着" "周" "遭"** "一"* "直"* "在"* "改"* ] |
                "v2:4" Word [ "变"*** _*** ] |
                "v2:5" Word [ "你" "对" "未"* "来"* "还"* "要"*+ "祈" "求"** ] |
                "v2:6" Word [ "些"** "什"** "么"*** ] |
                "v2:7" Word [ "将"* "来"* "有"* "天"* "我"* "们"* "会"* "老"* ] |
                "v2:8" Word [ "化"**+ _**+ "你" "还"*+ ] |

                // Pre-Chorus (8 bars with pickups into each phrase)
                "p:1" Word [ "要"*** _* "去"* "承"* "诺"* ] |
                "p:2" Word [ "些"* "什"* "么"*** "你" "知"*+ ] |
                "p:3" Word [ "道"*** "我"* "们"* "都"* "已"* ] |
                "p:4" Word [ "长"* "大"**+ _** "你" "还"*+ ] |
                "p:5" Word [ "要"*** _* "告"* "诉"* "我"* ] |
                "p:6" Word [ "些"* "什"* "么"*** "是"* "梦"* ] |
                "p:7" Word [ "想"*** "还"* "是"* "谎"** ] |
                "p:8" Word [ "言"*** _*** ] |

                // Chorus 1
                "c1:1" Word [ "度"** "过"** "高"* "山" "和" "海"* "洋"* ] |
                "c1:2" Word [ _*** _** "岁"* "月"* ] |
                "c1:3" Word [ "就"** "此"** "流"* "过"* "在"* "眼"* ] |
                "c1:4" Word [ "前"*** _** "还"* "记"* ] |
                "c1:5" Word [ "得"** "我"* "们"* "偷"* "偷"* "摸"* "摸"* ] |
                "c1:6" Word [ "学"** "抽"** "烟"*** ] |
                "c1:7" Word [ "那"**+ "年"* "我"* "们"* "十"* "九"* ] |
                "c1:8" Word [ "岁"*** _*** ] |

                // Chorus 2
                "c2:1" Word [ "经"** "过"** "风"* "霜" "和" "磨"* "炼"* ] |
                "c2:2" Word [ _*** _** "如"* "今"* ] |
                "c2:3" Word [ "谁"** "也"** "无"* "法"* "再"* "改"* ] |
                "c2:4" Word [ "变"*** _** "还"* "记"* ] |
                "c2:5" Word [ "得"** "我"* "们"* "一"* "起"* "许"* "下"* ] |
                "c2:6" Word [ "心"** "愿"*** _** ] |
                "c2:7" Word [ "那"**+ "年"* "我"* "们"* "十"* "九"* ] |
                "c2:8" Word [ "岁"*** _*** ] |

                // Chorus 3
                "c3:1" Word [ "随"** "着"** "时"* "间" "的" "变"* "迁"* ] |
                "c3:2" Word [ _*** _** "是"* "否"* ] |
                "c3:3" Word [ "应"** "该"** "勇"* "敢"* "地"* "面"* ] |
                "c3:4" Word [ "对"*** _** "别"* "再"* ] |
                "c3:5" Word [ "用"** "一"* "些"* "安"* "慰"* "自"* "己"* ] |
                "c3:6" Word [ "的"** "谎"** "言"*** ] |
                "c3:7" Word [ "再"**+ "次"* "欺"* "骗"* "你"* "自"* ] |
                "c3:8" Word [ "己"*** _*** ] |

                // Outro / Coda ("啦……还记得那年我们只有十九岁，现在已不再年轻")
                "o:1" Word [ "啦"*** _*** ] |
                "o:2" Word [ _*** _*** ] |
                "o:3" Word [ "啦"*** _*** ] |
                "o:4" Word [ _*** _** "还"* "记"* ] |
                "o:5" Word [ "得"** "那"* "年"* "我"* "们"* "只"* "有"* ] |
                "o:6" Word [ "十"** "九"** "岁"*** ] |
                "o:7" Word [ "现"**+ "在"* "已"* "不"* "再"* "年"* ] |
                "o:8" Word [ "轻"*** _*** ] |
                "o:9" Word [ _*** _*** ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:1" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "i:2" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "i:3" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:4" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ; "i:5" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "i:6" | ]
                } {
                    chord [ "C/G" 1 ]
                    guitar [ "C/G" 1 ; "i:7" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ; "i:8" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "G,Bm7" | ]
                    guitar [ "G,Bm7" | ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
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
                    chord [ "G,D/#F,Em" | ]
                    guitar [ "G,D/#F,Em" | ]
                    lyrics [ "v1:6" | @ 1 ; "v2:6" | @ 2 ]
                } {
                    chord [ "Am7,A7/#C" | ]
                    guitar [ "Am7,A7/#C" | ]
                    lyrics [ "v1:7" | @ 1 ; "v2:7" | @ 2 ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "v1:8" | @ 1 ; "v2:8" | @ 2 ]
                }
            ]}
            {pre_chorus PreChorus [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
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
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "p:4" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "p:5" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "p:6" | ]
                } {
                    chord [ "Am7,A7/#C" | ]
                    guitar [ "Am7,A7/#C" | ]
                    lyrics [ "p:7" | ]
                } {
                    chord [ "D" 1 ]
                    guitar [ "D" 1 ]
                    lyrics [ "p:8" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "G,Bm7" | ]
                    guitar [ "G,Bm7" | ]
                    lyrics [ "c1:1" | @ 1 ; "c2:1" | @ 2 ; "c3:1" | @ 3 ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c1:2" | @ 1 ; "c2:2" | @ 2 ; "c3:2" | @ 3 ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "c1:3" | @ 1 ; "c2:3" | @ 2 ; "c3:3" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:4" | @ 1 ; "c2:4" | @ 2 ; "c3:4" | @ 3 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c1:5" | @ 1 ; "c2:5" | @ 2 ; "c3:5" | @ 3 ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "c1:6" | @ 1 ; "c2:6" | @ 2 ; "c3:6" | @ 3 ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "c1:7" | @ 1 ; "c2:7" | @ 2 ; "c3:7" | @ 3 ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "c1:8" | @ 1 ; "c2:8" | @ 2 ; "c3:8" | @ 3 ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "G,Bm7" | ]
                    guitar [ "G,Bm7" | ]
                    lyrics [ "o:1" | ]
                } {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:2" | ]
                } {
                    chord [ "C,D7" | ]
                    guitar [ "C,D7" | ]
                    lyrics [ "o:3" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:4" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "o:5" | ]
                } {
                    chord [ "G,Em" | ]
                    guitar [ "G,Em" | ]
                    lyrics [ "o:6" | ]
                } {
                    chord [ "C,D" | ]
                    guitar [ "C,D" | ]
                    lyrics [ "o:7" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:8" | ]
                } {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "o:9" | ]
                }
            ]}
        ]
        Form: intro verse verse pre_chorus chorus chorus chorus outro
    }
}
