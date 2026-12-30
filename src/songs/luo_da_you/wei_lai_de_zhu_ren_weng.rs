use notation_tab::prelude::*;

pub fn main() {
    print_tab(&new_tab());
}

// 未来的主人翁 (Wei Lai De Zhu Ren Weng) - 罗大佑 (Luo Dayou)
// Source: Guitar-Books-05.pdf pp.51-53 (book pp.59-61, 1=G 4/4, 张学民编配)
// Lang: CN
// Status: playtest
// Tags: folk, rock, classic
pub fn new_tab() -> Tab {
    tab! {
        "b5681680-1529-425b-bc31-f4970ea58392"
        Meta: E Minor 4 _4 126
        Tracks: [
            {chord Chord [
                $duration = _1
                "Em" Chord ( 6: 3- 5 )
                "A7/#C" Chord ( 2: 3 5 7- /3 )
                "Cmaj7" Chord ( 4: 3 5 7 )
                "B7" Chord ( 3: 3 5 7- )
                "Am" Chord ( 2: 3- 5 )
                "C" Chord ( 4: 3 5 )
                "G" Chord ( 1: 3 5 )
                $duration = _1_2
                "#F,A" Chord [ ( 7: 3 5 ) ( 2: 3 5 ) ] |
                "#F,B7" Chord [ ( 7: 3 5 ) ( 3: 3 5 7- ) ] |
                "F,B7" Chord [ ( 7b: 3 5 ) ( 3: 3 5 7- ) ] |
                "C,B7" Chord [ ( 4: 3 5 ) ( 3: 3 5 7- ) ] |
                $duration = _1_4
                "#F,B7,Em" Chord [ ( 7: 3 5 ) ( 3: 3 5 7- ) ( 6: 3- 5 * ) ] |
            ]}
            {guitar Guitar [
                Fretboard
                $duration = _1
                "Em" Shape ( 0 2 2 0 0 0 )
                "A7/#C" Shape ( _ 4 2 0 2 0 )
                "Cmaj7" Shape ( _ 3 2 0 0 0 )
                "B7" Shape ( _ 2 1 2 0 2 )
                "B7;2fr" Shape ( _ 0 2 0 2 0 ) +2
                "Am" Shape ( _ 0 2 2 1 0 )
                "C" Shape ( _ 3 2 0 1 0 )
                "G" Shape ( 3 2 0 0 0 3 )
                $duration = _1_2
                "#F,A"
                    "#F;1" Shape ( 0 2 2 1 0 0 ) +2
                    "A;1" Shape ( _ 0 2 2 2 0 ) |
                "#F,B7"
                    "#F;2" Shape ( 0 2 2 1 0 0 ) +2
                    "B7;1" Shape ( _ 2 1 2 0 2 ) |
                "F,B7"
                    "F;1" Shape ( 0 2 2 1 0 0 ) +1
                    "B7;2" Shape ( _ 2 1 2 0 2 ) |
                "C,B7"
                    "C;1" Shape ( _ 3 2 0 1 0 )
                    "B7;3" Shape ( _ 2 1 2 0 2 ) |
                "#F,B7,Em"
                    $duration = _1_4
                    "#F;3" Shape ( 0 2 2 1 0 0 ) +2
                    "B7;4" Shape ( _ 2 1 2 0 2 )
                    $duration = _1_2
                    "Em;1" Shape ( 0 2 2 0 0 0 ) |

                // Signature Intro TAB (7 bars, pp.51 top)
                $duration = _1_8
                "i:em" Pick [ 6 4 2 4 3 2 4@2, 4@2, 4@1, 4@0, ] |
                "i:a7c" Pick [ 5@4 4 2 4 3 4 2 3 ] |
                "i:cmaj7" Pick [ (5 4 3 2 1 *) 2 4 3 4 5@2, 5@2, 6@3, 6@2, ] |
                "i:em_end" Pick [ 6 4 2 4 3 4 2 3 ] |

                // Signature Interlude Solo TAB (8 bars, p.52 bottom + p.53 top)
                "s:1" Pick [ 2@5, 2@0, 2@5, 2@7, 2@8 2@7 2@5 2@8 2@4 2@5 ] |
                "s:2" Pick [ 2@7 2@7, 2@5, 2@4 2@4, 2@5, 2@7* 2@7* ] |
                "s:3" Pick [ 2@7 2@7, 2@8, 2@10 2@8 2@10 2@8 2@7* ] |
                "s:4" Pick [ 2@8 2@8 3@11 2@8 2@8 2@10 2@10, 2@12, 2@10, 2@12, ] |
                "s:5" Pick [ 1@12, 1@10, 2@13, 2@12, 2@10 2@12 2@13, 2@10, 2@12 2@13* ] |
                "s:6" Pick [ 2@12 2@12 2@10 2@8 2@8 2@7 2@8 2@8 ] |
                "s:7" Pick [ 2@7, 3@9, 3@8, 3@9, 2@7 3@8 1@12 2@12 2@5, 2@7, 2@8 ] |
                "s:8" Pick [ 2@8 2@12 2@10 2@12 2@10 2@8 3@9 3@9 ] |
            ]}
            {lyrics Lyrics [
                $duration = _1_8
                // Intro bar 7 pickup ("你")
                "i:pickup" Word [ _** _* _ "你" ] |

                // Verse A — Pass 1 (@ 1)
                "a1:1" Word [ "走" "过" "林", "立", "的" "高", "楼", "大" "厦"* ] |
                "a1:2" Word [ "穿", "过", "那", "些", "拥", "挤", "的" "人"** ] |
                "a1:3" Word [ "望", "着", "一", "个", "现", "代", "化" "的"* "都" "市" ] |
                "a1:4" Word [ "泛", "起", "一", "片", "水", "银", "灯"** _ ] |
                "a1:5" Word [ "忽" "然" "想", "起", "那" "遥", "远", "的" "过" "去" ] |
                "a1:6" Word [ "未" "曾" "实", "现", "的" "梦"** ] |
                "a1:7" Word [ "曾", "经", "一", "度", "人", "们", "告" "诉" "你" "说", "你", "是" ] |
                "a1:8" Word [ "未", "来", "的" "主", "人", "翁"** _ ] |

                // Verse A — Pass 2 (@ 2)
                "a2:1" Word [ "人" "潮" "汹", "涌", "的" "十", "字", "路" "口"* ] |
                "a2:2" Word [ "每", "个", "人", "在", "痴", "痴", "地" "等"** ] |
                "a2:3" Word [ "每", "个", "人", "的", "眼", "睛", "都"* "望", "着", "那", "象", "征" ] |
                "a2:4" Word [ "命", "运", "的" "红", "绿", "灯"*+ _ "在" ] |
                "a2:5" Word [ "红" "橙" "黄", "绿", "的" "世", "界", "里" "你" "这" ] |
                "a2:6" Word [ "未" "来" "的", "主", "人" "翁"** ] |
                "a2:7" Word [ "在", "每", "一", "张", "陌", "生", "的" "面" "孔" "里", "寻", "找" ] |
                "a2:8" Word [ "儿" "时" "的" "光" "荣"** ] |

                // Chorus B (8 bars)
                "b:1" Word [ "每", "一", "个" "今", "天", "来" "到"* "世", "界", "的" ] |
                "b:2" Word [ "婴"** "孩"** ] |
                "b:3" Word [ "张", "大", "了" "眼" "睛" "摸", "索", "着" "一" "个" ] |
                "b:4" Word [ "真" "心" "的" "关" "怀"** ] |
                "b:5" Word [ "每", "一", "个" "来" "到" "世", "界", "的" "生", "命", "在" ] |
                "b:6" Word [ "期"** "待"** ] |
                "b:7" Word [ "因", "为", "我", "们", "改", "变", "的" "世", "界", "将" "是"* ] |
                "b:8" Word [ "他" "们" "的" "未" "来"* _ "别" ] |

                // Verse C (8 bars)
                "c:1" Word [ "以" "为" "我", "们", "的" "孩", "子", "们" "太" "小" ] |
                "c:2" Word [ "他", "们", "什", "么", "都", "不", "懂"*+ _ "我" ] |
                "c:3" Word [ "听", "到", "那" "无", "言", "的" "抗", "议", "在" "他" "们" ] |
                "c:4" Word [ "悄", "悄", "的" "睡", "梦", "中"** _ ] |
                "c:5" Word [ "我", "们", "不", "要", "一", "个", "被" "科" "学" "游" "戏" ] |
                "c:6" Word [ "污" "染" "的" "天" "空"** ] |
                "c:7" Word [ "我", "们", "不", "要", "被", "你", "们" "发", "明", "变" "成"* ] |
                "c:8" Word [ "电" "脑" "儿"+ "童", _** ] |

                // Verse D (12 bars)
                "d:1" Word [ "一" "天" "孩", "子", "们", "会", "告", "诉", "他", "们", "后" "代" ] |
                "d:2" Word [ "你", "们", "要" "守", "规", "矩"** _ ] |
                "d:3" Word [ "格", "言", "象" "玩" "具" "风", "筝", "在" "风" "里" ] |
                "d:4" Word [ "飘" "来" "飘", "去", _* _* "当" ] |
                "d:5" Word [ "未", "来", "的" "世", "界", "里" "充", "满", "了" "一" "些" ] |
                "d:6" Word [ "陌" "生" "的" "旋" "律"** ] |
                "d:7" Word [ "或", "许", "会" "想" "起" "现", "在", "这" "首"* ] |
                "d:8" Word [ "古" "老" "的" "歌" "曲"** ] |
                "d:9" Word [ "飘", "来", "飘" "去"*+ _ "就", "这", "么" ] |
                "d:10" Word [ "飘", "来", "飘" "去"**+ ] |
                "d:11" Word [ "飘", "来", "飘" "去"*+ _ "就", "这", "么" ] |
                "d:12" Word [ "飘", "来", "飘" "去"**+ ] |

                // Outro / Climax (12 bars)
                "o:1" Word [ "我", "们", "不", "要", "一", "个", "被" "科" "学" "游" "戏" ] |
                "o:2" Word [ "污" "染" "的" "天" "空"** ] |
                "o:3" Word [ "我", "们", "不", "要", "一", "个", "被" "现", "实", "生" "活"* ] |
                "o:4" Word [ "超" "越" "的"* "时"* "空"* ] |
                "o:5" Word [ "我", "们", "不", "要", "一", "个", "越", "来", "越"* "远"* ] |
                "o:6" Word [ "模", "糊", "的" "水" "平" "线"** ] |
                "o:7" Word [ "我", "们", "不", "要", "一", "个", "越", "来", "越"* "近"* ] |
                "o:8" Word [ "沉" "默" "的" "春" "天"** ] |
                "o:9" Word [ "我", "们", "不", "要", "被", "你", "们" "发", "明", "变" "成"* ] |
                "o:10" Word [ "电" "脑" "儿" "童"** _ ] |
                "o:11" Word [ "我", "们", "不", "要", "被", "你", "们" "妄" "想" "变" "成" ] |
                "o:12" Word [ "钥" "匙" "儿" "童"** _ ] |
            ]}
        ]
        Sections: [
            {intro Intro [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:em" | ]
                }
                {
                    chord [ "A7/#C" 1 ]
                    guitar [ "A7/#C" 1 ; "i:a7c" | ]
                }
                {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ; "i:cmaj7" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:em" | ]
                }
                {
                    chord [ "A7/#C" 1 ]
                    guitar [ "A7/#C" 1 ; "i:a7c" | ]
                }
                {
                    chord [ "Cmaj7" 1 ]
                    guitar [ "Cmaj7" 1 ; "i:cmaj7" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "i:em_end" | ]
                    lyrics [ "i:pickup" | ]
                }
            ]}
            {verse VerseA [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "a1:1" | @ 1 ; "a2:1" | @ 2 ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "a1:2" | @ 1 ; "a2:2" | @ 2 ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "a1:3" | @ 1 ; "a2:3" | @ 2 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "a1:4" | @ 1 ; "a2:4" | @ 2 ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "a1:5" | @ 1 ; "a2:5" | @ 2 ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "a1:6" | @ 1 ; "a2:6" | @ 2 ]
                }
                {
                    chord [ "#F,A" | ]
                    guitar [ "#F,A" | ]
                    lyrics [ "a1:7" | @ 1 ; "a2:7" | @ 2 ]
                }
                {
                    chord [ "#F,B7" | @ 1 ; "#F,B7,Em" | @ 2 ]
                    guitar [ "#F,B7" | @ 1 ; "#F,B7,Em" | @ 2 ]
                    lyrics [ "a1:8" | @ 1 ; "a2:8" | @ 2 ]
                }
            ]}
            {chorus ChorusB [
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:1" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:2" | ]
                }
                {
                    chord [ "F,B7" | ]
                    guitar [ "F,B7" | ]
                    lyrics [ "b:3" | ]
                }
                {
                    chord [ "C,B7" | ]
                    guitar [ "C,B7" | ]
                    lyrics [ "b:4" | ]
                }
                {
                    chord [ "C" 1 ]
                    guitar [ "C" 1 ]
                    lyrics [ "b:5" | ]
                }
                {
                    chord [ "G" 1 ]
                    guitar [ "G" 1 ]
                    lyrics [ "b:6" | ]
                }
                {
                    chord [ "F,B7" | ]
                    guitar [ "F,B7" | ]
                    lyrics [ "b:7" | ]
                }
                {
                    chord [ "C,B7" | ]
                    guitar [ "C,B7" | ]
                    lyrics [ "b:8" | ]
                }
            ]}
            {bridge VerseC [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:1" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "c:2" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "c:3" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:4" | ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "c:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "c:6" | ]
                }
                {
                    chord [ "#F,A" | ]
                    guitar [ "#F,A" | ]
                    lyrics [ "c:7" | ]
                }
                {
                    chord [ "#F,B7,Em" | ]
                    guitar [ "#F,B7,Em" | ]
                    lyrics [ "c:8" | ]
                }
            ]}
            {solo Interlude [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:1" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ; "s:2" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ; "s:3" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:4" | ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ; "s:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ; "s:6" | ]
                }
                {
                    chord [ "#F,A" | ]
                    guitar [ "#F,A" | ; "s:7" | ]
                }
                {
                    chord [ "#F,B7,Em" | ]
                    guitar [ "#F,B7,Em" | ; "s:8" | ]
                }
            ]}
            {interlude VerseD [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "d:1" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "d:2" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "d:3" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "d:4" | ]
                }
                {
                    chord [ "Am" 1 ]
                    guitar [ "Am" 1 ]
                    lyrics [ "d:5" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "d:6" | ]
                }
                {
                    chord [ "#F,A" | ]
                    guitar [ "#F,A" | ]
                    lyrics [ "d:7" | ]
                }
                {
                    chord [ "#F,B7,Em" | ]
                    guitar [ "#F,B7,Em" | ]
                    lyrics [ "d:8" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "d:9" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "d:10" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "d:11" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "d:12" | ]
                }
            ]}
            {outro Outro [
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:1" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "o:2" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7;2fr" 1 ]
                    lyrics [ "o:3" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:4" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:5" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "o:6" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7;2fr" 1 ]
                    lyrics [ "o:7" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:8" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:9" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7" 1 ]
                    lyrics [ "o:10" | ]
                }
                {
                    chord [ "B7" 1 ]
                    guitar [ "B7;2fr" 1 ]
                    lyrics [ "o:11" | ]
                }
                {
                    chord [ "Em" 1 ]
                    guitar [ "Em" 1 ]
                    lyrics [ "o:12" | ]
                }
            ]}
        ]
        Form: intro verse verse chorus bridge solo interlude outro
    }
}
