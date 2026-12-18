// Browser adapters for legacy libraries. Native code never loads.
var fname, handle;
fname=global.pr_browser_exports[argument0];
// A desktop screenshot plugin cannot access anything outside the game.
// Supply a virtual wallpaper on a game surface, saved only in the VFS.
if global.pr_browser_library[argument0]=="shot.dll" && fname=="shot" {
    var wall, sw, sh, dest, col, band, xpos, ypos, oldcolor;
    dest=string(argument1);
    repeat(4) dest=string_delete(dest,1,string_pos(",",dest));
    if dest=="" return "";
    sw=clamp(display_get_width(),1,2560);
    sh=clamp(display_get_height(),1,1440);
    wall=surface_create(sw,sh);
    if wall<0 return "";
    oldcolor=draw_get_color();
    surface_set_target(wall);
    draw_clear(make_color_rgb(16,22,36));
    for(band=0;band<96;band+=1) {
        col=merge_color(make_color_rgb(13,20,42),make_color_rgb(38,118,132),band/96);
        draw_set_color(col);
        draw_rectangle(0,band*sh/96,sw,(band+1)*sh/96+1,false);
    }
    draw_set_color(make_color_rgb(173,232,212));
    for(band=0;band<150;band+=1) draw_point((band*347) mod sw,(band*band*17) mod (sh*0.68));
    draw_circle(sw*0.72,sh*0.31,sh*0.088,false);
    for(band=0;band<3;band+=1) {
        draw_set_color(make_color_rgb(18-band*4,63-band*16,83-band*17));
        for(xpos=0;xpos<sw;xpos+=4) {
            ypos=sh*(0.59+band*0.125+sin(xpos*0.013+band*8)*0.07+cos(xpos*0.005)*0.06);
            draw_rectangle(xpos,ypos,xpos+4,sh,false);
        }
    }
    draw_set_color(oldcolor);
    surface_reset_target();
    surface_save(wall,dest);
    surface_free(wall);
    return dest;
}
if global.pr_browser_library[argument0]=="ultracrypt.dll" && fname=="crypt" {
    if argument3!=1 return false;
    return pr_resource_toggle(argument1,argument2);
}
// Some versions of SuperSound use decimal strings for all handles.
if string_copy(fname,1,3)=="ss_" {
    if fname=="ss_loadsound" {
        handle=sound_add(argument1,0,true);
        if is_string(argument1) variable_global_set("pr_clip_"+string_lower(filename_name(argument1)),handle);
        if global.pr_string_result[argument0] return string(handle);
        return handle;
    }
    if argument_count>1 && is_string(argument1) && fname!="ss_loadsound" && fname!="ss_init" {
        var clip;
        clip="pr_clip_"+string_lower(filename_name(argument1));
        if variable_global_exists(clip) argument1=variable_global_get(clip);
        else if argument1!="" && (string_digits(argument1)==argument1 || argument1=="-1") argument1=real(argument1);
        else return false;
    }
    if fname=="ss_issoundplaying" && global.pr_string_result[argument0] {
        if !sound_exists(argument1) return "-1";
        if sound_isplaying(argument1) return "1";
        return "0";
    }
}
if global.pr_browser_library[argument0]=="gmphysics.dll" {
    return external_call($5053,fname,argument1,argument2,argument3,argument4,argument5,argument6,argument7);
}
if global.pr_browser_library[argument0]=="http_dll.dll" {
    // No HTTP worker or sockets are available in the offline player.
    switch(fname) {
        case "http_initerror": return true;
        case "http_startthread": case "http_stopthread":
        case "http_handlesockets": return false;
    }
}
// HighResTimer2 reports time in microseconds by default. The runtime's
// monotonic clock has millisecond precision. Read it once per request.
if global.pr_browser_library[argument0]=="highrestimer2.dll" {
    var stamp, elapsed;
    stamp=current_time;
    switch(fname) {
        case "initialize":
            global.pr_clock_zero=stamp;
            global.pr_clock_prev=stamp;
            global.pr_clock_rate=1000000;
            return true;
        case "getfrequency": return 1000;
        case "getresolution": return global.pr_clock_rate;
        case "setresolution":
            if argument1<=0 return false;
            global.pr_clock_rate=argument1;
            return true;
        case "timenow": return (stamp-global.pr_clock_zero)*global.pr_clock_rate/1000;
        case "deltatime":
            elapsed=stamp-global.pr_clock_prev;
            global.pr_clock_prev=stamp;
            return elapsed*global.pr_clock_rate/1000;
    }
}
// This simulator only implements the point/line API. All of the supplied
// geometry, input, UI and level logic still come from the project.
if global.pr_browser_library[argument0]=="game.dll" {
    switch(fname) {
        case "get_x": case "get_y":
            return external_call($5052,fname,argument1,x,y);
        case "reset": case "col_clear": case "step": case "get_speed":
            return external_call($5052,fname);
        case "create_accel": case "delete_accel":
            return external_call($5052,fname,argument1,argument2);
        case "create_point": case "delete_point":
            return external_call($5052,fname,argument1,argument2,argument3);
        case "init":
            if argument_count==4 return external_call($5052,fname,argument1,argument2,argument3);
            break;
        case "create_line": case "delete_line":
            return external_call($5052,fname,argument1,argument2,argument3,argument4,argument5);
        case "music_set_pitch":
            // Legacy playback rates are unavailable. Leave the sample unpitched.
            return false;
    }
}
switch(fname) {
    case "ss_init":
        sound_global_volume(1);
        return "Yes";
    case "fmodallstop":
    case "ss_unload":
    case "fmodfree":
        sound_stop_all();
        return 0;
    case "fmodinit":
    case "bgm_init":
    case "init":
        global.pr_music=-1;
        global.pr_loop=false;
        return true;
    case "music_load":
    case "fmodsoundadd":
        return sound_add(argument1,0,true);
    case "music_set_repeat":
        global.pr_repeat=argument2; return 0;
    case "music_play":
        if !sound_exists(argument1) return false;
        if variable_global_exists("pr_repeat") {if global.pr_repeat return sound_loop(argument1);}
        return sound_play(argument1);
    case "fmodsoundsetlooppoints":
        // The browser backend only loops whole samples.
        return false;
    case "fmodinstanceaddeffect":
    case "fmodeffectfree":
        // No native DSP handle exists on the browser audio backend.
        return 0;
    case "fmodupdate":
        // WebAudio advances the mixer independently of game steps.
        // Spatial FMOD channels are not supported.
        return 0;
    case "ss_getsoundlength":
    case "fmodsoundgetlength":
        // WebAudio decoding is asynchronous. Report an unknown duration.
        return -1;
    case "fmodsoundplay":
    case "fmodsoundloop":
        // FMOD uses zero for an invalid voice. The browser mixer controls
        // all simultaneous copies of the same sample together.
        if !sound_exists(argument1) return 0;
        handle=argument1+1;
        global.pr_voice_volume[handle]=1;
        global.pr_voice_paused[handle]=(argument2!=0);
        sound_volume(argument1,!global.pr_voice_paused[handle]);
        if fname=="fmodsoundloop" sound_loop(argument1);
        else sound_play(argument1);
        return handle;
    case "fmodinstancegetvolume":
    case "fmodinstancesetvolume":
    case "fmodinstancegetpaused":
    case "fmodinstancesetpaused":
    case "fmodinstanceisplaying":
    case "fmodinstancestop":
        handle=argument1;
        if handle<=0 || !sound_exists(handle-1) return 0;
        switch (fname) {
            case "fmodinstancegetvolume": return global.pr_voice_volume[handle];
            case "fmodinstancegetpaused": return global.pr_voice_paused[handle];
            case "fmodinstanceisplaying": return sound_isplaying(handle-1);
            case "fmodinstancestop": sound_stop(handle-1); return true;
            case "fmodinstancesetpaused": global.pr_voice_paused[handle]=argument2; break;
            case "fmodinstancesetvolume": global.pr_voice_volume[handle]=max(0,min(1,argument2)); break;
        }
        sound_volume(handle-1,global.pr_voice_volume[handle]*!global.pr_voice_paused[handle]);
        return true;
    case "ss_playsound":
        if sound_exists(argument1) return sound_play(argument1);
        return false;
    case "ss_loopsound":
        if sound_exists(argument1) return sound_loop(argument1);
        return false;
    case "music_stop":
    case "fmodsoundstop":
    case "ss_stopsound":
        if sound_exists(argument1) sound_stop(argument1);
        return 0;
    case "music_unload":
    case "ss_freesound":
        if sound_exists(argument1) sound_delete(argument1);
        return 0;
    case "music_isplaying":
    case "fmodsoundisplaying":
    case "ss_issoundplaying":
        return sound_isplaying(argument1);
    case "music_set_volume":
    case "fmodsoundsetmaxvolume":
        if sound_exists(argument1) sound_volume(argument1,real(argument2));
        return 0;
    case "ss_setsoundfreq":
        if sound_exists(argument1) {
            global.pr_sound_freq[argument1]=real(argument2);
            sound_frequency(argument1,real(argument2)/100000);
        }
        return 0;
    case "ss_getsoundfreq":
        if variable_global_exists("pr_sound_freq") return string(global.pr_sound_freq[argument1]);
        return "44100";
    case "ss_setsoundvol":
        if sound_exists(argument1) sound_volume(argument1,power(10,real(argument2)/2000));
        return 0;
    case "ss_setsoundpan":
        if sound_exists(argument1) sound_pan(argument1,real(argument2)/10000);
        return 0;
    case "loadsong":
        handle=sound_add(argument2,0,true);
        global.pr_music_tracks[argument1]=handle;
        return sound_exists(handle);
    case "setlooping":
        global.pr_loop=argument1;
        return true;
    case "setorder":
        // Web Audio cannot seek to a module order. Let gameplay continue
        // with an explicit failure result for callers that handle it.
        return false;
    case "getorder":
    case "getpattern":
        // There is no active tracker pattern on the WebAudio sample backend.
        // Do not trigger music cues for pattern zero when a module is silent.
        return -1;
    case "setmastervolume":
        sound_global_volume(min(1,argument1/255));
        return true;
    case "fmodmastersetvolume":
        sound_global_volume(max(0,min(1,argument1)));
        return true;
    case "playsong":
        if sound_exists(global.pr_music) sound_stop(global.pr_music);
        global.pr_music=global.pr_music_tracks[argument1];
        if !sound_exists(global.pr_music) return false;
        if global.pr_loop return sound_loop(global.pr_music);
        return sound_play(global.pr_music);
    case "song_isplaying":
        if !variable_global_exists("pr_music") return false;
        if !sound_exists(global.pr_music) return false;
        return sound_isplaying(global.pr_music);
    case "song_vol":
    case "song_pause":
    case "song_unpause":
        if !variable_global_exists("pr_track_gain") global.pr_track_gain=1;
        if fname=="song_vol" global.pr_track_gain=clamp(argument1/100,0,1);
        if !sound_exists(global.pr_music) return false;
        sound_volume(global.pr_music,global.pr_track_gain*(fname!="song_pause"));
        return true;
    case "song_play":
        if sound_exists(global.pr_music) sound_stop(global.pr_music);
        global.pr_music=sound_add(argument1,0,true);
        if sound_exists(global.pr_music) return sound_loop(global.pr_music);
        return false;
    case "stopsong":
    case "song_stop":
    case "close":
        if sound_exists(global.pr_music) sound_stop(global.pr_music);
        return 0;
    case "closesock":
        // No socket was opened by the offline backend. Report an invalid
        // handle so cleanup during offline menu transitions can complete.
        return -1;
    case "dllinit":
        // The network bridge is unavailable in the offline browser.
        return false;
    default:
        show_error("Unsupported external function: "+string(fname),true);
        return 0;
}
