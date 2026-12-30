use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 水中花 (Flowers in the Water) - 谭咏麟 (Alan Tam)
// Source: 阿潘音乐工场 F调指法弹唱六线谱 (原调 1=E, 选调 1=F, 4/4) — 52cmajor.com/tab/72415682513854474
// Lang: CN
// Status: playtest
// Tags: cantopop, ballad, classic
// Tier 2: Accurate Engraved Songbook (F-key Capo 0 + Intro & Interlude Solo TAB + exact bar pickups)
pub fn new_tab() -> Tab {
    tab! {
        "f110a562-76c1-4583-a067-b0758534242d"
        Meta: F Major 4 _4 72
        Tracks: [
            {chord Chord [
                $duration = _1
                "F" Chord ( 1: 3 5 )
                "Gm" Chord ( 2: 3- 5 )
                "C" Chord ( 5: 3 5 )
                "Dm7" Chord ( 6: 3- 5 7- )
                "Bb" Chord ( 4: 3 5 )
                $duration = _1_2
                "F,Am" Chord [ ( 1: 3 5 ) ( 3: 3- 5 ) ] |
                "Gm,C" Chord [ ( 2: 3- 5 ) ( 5: 3 5 ) ] |
                "F,C" Chord [ ( 1: 3 5 ) ( 5: 3 5 ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "F" Shape ( 0 2 2 1 0 0 ) +1
                "Gm" Shape ( 0 2 2 0 0 0 ) +3
                "C" Shape ( _ 3 2 0 1 0 )
                "Dm7" Shape ( _ _ 0 2 1 1 )
                "Bb" Shape ( _ 0 2 2 2 0 ) +1
                $duration = _1_2
                "F,Am"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "Am;1" Shape ( _ 0 2 2 1 0 ) |
                "Gm,C"
                    "Gm;1" Shape ( 0 2 2 0 0 0 ) +3
                    "C;1" Shape ( _ 3 2 0 1 0 ) |
                "F,C"
                    "F;2" Shape ( 0 2 2 1 0 0 ) +1
                    "C;2" Shape ( _ 3 2 0 1 0 ) |
                $duration = _1_16
                // Intro melody TAB (2 bars)
                "i:1" Pick [ 2@6* 3@5* 3@7* 2@6* 2@5* 3@5* 3@7* 2@6* ] |
                "i:2" Pick [ 2@8** 3@7** 1@5*+ 1@8*+ 2@8* ] |
                // Interlude high-register solo TAB (5 bars)
                "s:1" Pick [ 1@13* 2@13* 1@10* 2@10 2@13 2@13** 2@10 2@12 1@10* ] |
                "s:2" Pick [ 2@12**+ 1@10* 3@12** 2@10 2@12 1@10* ] |
                "s:3" Pick [ 2@12**+ 1@10* 3@12**+ 3@12* ] |
                "s:4" Pick [ 3@10* 2@10* 2@10** _*** ] |
                "s:5" Pick [ 3@10* 2@10* 2@10** _*** ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_16
                // Verse (repeated twice with 1./2. volta endings)
                "v1:1" Word [ "这"* "个"* "深"* "夜"* "里"** "没" "法" "可"* ] |
                "v1:2" Word [ "以"**+ "安"* "睡"** "卧" "看" "天"* ] |
                "v1:3" Word [ "空"**+ "洒"* "泪"**+ "任"* ] |
                "v1:4" Word [ "寒"* "风"* "吹"** _*** ] |

                "v2:1" Word [ "冰"* "冷"* "的"* "梦"* "里"** "没" "法" "跟"* ] |
                "v2:2" Word [ "你"**+ "相"* "聚"** "也" "许" "心"* ] |
                "v2:3" Word [ "里"**+ "的"* "泪"**+ "未"* ] |
                "v2:4" Word [ "能"* "抹"* "去"** _** "缘"* "份"* ] |

                // Pre-Chorus (8 bars)
                "p:1" Word [ "让"* "我"* "去"* "握"* "碎"** "彼"* "此"* ] |
                "p:2" Word [ "相"* "爱"* "太"* "苦"* "累"**+ "不" "想" ] |
                "p:3" Word [ "跌"* "进"* "这"* "火"* "堆"**+ "但" "愿" ] |
                "p:4" Word [ "忘"* "怀"* "甜"* "梦"* "里"** "还"* "是"* ] |
                "p:5" Word [ "让"* "我"* "去"* "面"* "对"** "尽"* "管"* ] |
                "p:6" Word [ "加"* "上"* "我"* "的"* "罪"**+ "丝" "丝" ] |
                "p:7" Word [ "温"* "馨"* "的"* "发"* "堆"**+ "我" "愿" ] |
                "p:8" Word [ "来"* "占"* "据"** _** _* "如"* ] |

                // Chorus (8 bars, ends on fine)
                "c:1" Word [ "倒"* "影"* "水"* "中"* "的"* "鲜" "花" _* "只" "可" ] |
                "c:2" Word [ "看"* "看"* "未"* "能"* "摘" "去"*+ _*+ "如" ] |
                "c:3" Word [ "飘"* "于"* "风"* "中"* "的"* "花" "香" _* "虚" "虚" ] |
                "c:4" Word [ "渺"* "渺"* "淡"* "然"* "逝" "去"*+ _* "然" "而" ] |
                "c:5" Word [ "让"* "我"* "见"* "着"* "你"** "不"* "想"* ] |
                "c:6" Word [ "多"* "次"* "去"* "躲"* "避"**+ "风" "风" ] |
                "c:7" Word [ "雨"* "雨"* "我"* "都"* "不"* "畏"* "惧"* "但"* ] |
                "c:8" Word [ "求"* "共"* "醉"** _*** ] |

                // Interlude bar 5 pickup -> Pre-Chorus 2
                "s:5" Word [ _*** _** "缘"* "份"* ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "F,Am" | ]
                    guitar [ "F,Am" | ; "i:1" | ]
                } {
                    chord [ "Gm,C" | ]
                    guitar [ "Gm,C" | ; "i:2" | ]
                }
            ]}
            {verse Verse [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "v1:1" | @ 1 ; "v2:1" | @ 2 ]
                } {
                    chord [ "Gm" 1 ]
                    guitar [ "Gm" 1 ]
                    lyrics [ "v1:2" | @ 1 ; "v2:2" | @ 2 ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "v1:3" | @ 1 ; "v2:3" | @ 2 ]
                } {
                    chord [ "F,C" | @ 1 ; "F" 1 @ 2 ]
                    guitar [ "F,C" | @ 1 ; "F" 1 @ 2 ]
                    lyrics [ "v1:4" | @ 1 ; "v2:4" | @ 2 ]
                }
            ]}
            {prechorus PreChorus [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "p:1" | ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "p:2" | ]
                } {
                    chord [ "Gm" 1 ]
                    guitar [ "Gm" 1 ]
                    lyrics [ "p:3" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "p:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "p:5" | ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "p:6" | ]
                } {
                    chord [ "Gm,C" | ]
                    guitar [ "Gm,C" | ]
                    lyrics [ "p:7" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "p:8" | ]
                }
            ]}
            {chorus Chorus [
                {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c:1" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:2" | ]
                } {
                    chord [ "Bb" 1 ]
                    guitar [ "Bb" 1 ]
                    lyrics [ "c:3" | ]
                } {
                    chord [ "F,C" | ]
                    guitar [ "F,C" | ]
                    lyrics [ "c:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:5" | ]
                } {
                    chord [ "Dm7" 1 ]
                    guitar [ "Dm7" 1 ]
                    lyrics [ "c:6" | ]
                } {
                    chord [ "Gm,C" | ]
                    guitar [ "Gm,C" | ]
                    lyrics [ "c:7" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ]
                    lyrics [ "c:8" | ]
                }
            ]}
            {interlude Interlude [
                {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "s:1" | ]
                } {
                    chord [ "Gm" 1 ]
                    guitar [ "Gm" 1 ; "s:2" | ]
                } {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ; "s:3" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "s:4" | ]
                } {
                    chord [ "F" 1 ]
                    guitar [ "F" 1 ; "s:5" | ]
                    lyrics [ "s:5" | ]
                }
            ]}
        ]
        Form: intro verse verse prechorus chorus interlude prechorus chorus
    }
}
