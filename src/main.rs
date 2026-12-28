use notation_tab::prelude::*;

pub mod songs;
pub mod drafts;

pub fn main() {
    //drafts
    write_tab(&drafts::song_bie::new_tab(), "tabs/drafts/song_bie.ron");
    write_tab(&drafts::xiao_cheng_gu_shi::new_tab(), "tabs/drafts/xiao_cheng_gu_shi.ron");
    write_tab(&drafts::xia_ri_li_zui_hou_de_mei_gui::new_tab(), "tabs/drafts/xia_ri_li_zui_hou_de_mei_gui.ron");
    write_tab(&drafts::close_to_you::new_tab(), "tabs/drafts/close_to_you.ron");
    //songs
    write_tab(&songs::chyi_yu::gan_lan_shu::new_tab(), "tabs/songs/chyi_yu/gan_lan_shu.ron");
    write_tab(&songs::eason_chen::fu_shi_shan_xia::new_tab(), "tabs/songs/eason_chen/fu_shi_shan_xia.ron");
    write_tab(&songs::eason_chen::hao_jiu_bu_jian::new_tab(), "tabs/songs/eason_chen/hao_jiu_bu_jian.ron");
    write_tab(&songs::eason_chen::ni_de_bei_bao::new_tab(), "tabs/songs/eason_chen/ni_de_bei_bao.ron");
    write_tab(&songs::eason_chen::shi_nian::new_tab(), "tabs/songs/eason_chen/shi_nian.ron");
    write_tab(&songs::ma_zhao_jun::na_nian_wo_men_shi_jiu_sui::new_tab(), "tabs/songs/ma_zhao_jun/na_nian_wo_men_shi_jiu_sui.ron");
    write_tab(&songs::qi_qin::wai_mian_de_shi_jie::new_tab(), "tabs/songs/qi_qin/wai_mian_de_shi_jie.ron");
    write_tab(&songs::pu_shu::bai_hua_lin::new_tab(), "tabs/songs/pu_shu/bai_hua_lin.ron");
    write_tab(&songs::jay::long_juan_feng::new_tab(), "tabs/songs/jay/long_juan_feng.ron");
    write_tab(&songs::wang_jie::anne::new_tab(), "tabs/songs/wang_jie/anne.ron");
    write_tab(&songs::luo_da_you::ge::new_tab(), "tabs/songs/luo_da_you/ge.ron");
}
