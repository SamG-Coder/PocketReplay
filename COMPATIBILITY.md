# Archive compatibility

The sample covers the 100 most downloaded titles in the [YoYo Games Archive](https://yygarchive.org/) catalogue snapshot. The check runs each downloaded file individually in a clean offline Edge context with WebGPU. It never runs a Windows executable natively.

**99 projects recovered · 99 rendered starts · 94 room previews · 97 eligible for bulk import · 97 input replays passed**

## Gameplay checks

The replays in [tests/gameplay.py](tests/gameplay.py) send keyboard and mouse input in the browser. They observe the running game to check the steps below. A passing replay covers the listed actions only. These are the latest recorded results for each rank, collected during development across successive builds.

| Rank | Archive entry | Last replay |
| ---: | --- | --- |
| 1 | [Crimelife 2](https://yygarchive.org/#game=14296) | Entered city, mouse look, walked to motorcycle, rode, steered, dismounted, panned map and returned |
| 2 | [Mario Kart 64](https://yygarchive.org/#game=2200) | Race start and acceleration verified |
| 3 | [Death Worm](https://yygarchive.org/#game=72097) | Moved the worm, restarted, returned to menu, opened and closed high scores |
| 4 | [Mario Builder V11-4](https://yygarchive.org/#game=39115) | Selected the example, continued past intro, navigated map, moved and jumped in Area 1 |
| 5 | [Smash Bros Rumble V0_7](https://yygarchive.org/#game=43778) | Placed two player tokens, selected challenge, moved and jumped, sent attack, special and guard inputs |
| 6 | [Crimelife III](https://yygarchive.org/#game=49250) | Started a new game, watched the taxi intro, walked in the city, opened and closed the map |
| 7 | [Warrior Cats- Untold Tales](https://yygarchive.org/#game=163818) | Created a cat, talked using Ctrl, dismissed a boundary warning, collected chervil and delivered it to Treekit |
| 8 | [Shotgun FunFun](https://yygarchive.org/#game=63494) | Moved, fired, ended round with F2, passed high-score screen and started another round |
| 9 | [Sonic Zone](https://yygarchive.org/#game=2699) | Started a new game, ran, jumped and reached the next platform with the camera following |
| 10 | [Coaster Rider](https://yygarchive.org/#game=2745) | Opened level one, drew rails, rode the train, collected a star and reset. Physics is approximate. |
| 11 | [Naruto-The Shinobi Wars V6 ADV](https://yygarchive.org/#game=7108) | Selected one-player Versus, chose two fighters and Grasslands, moved and threw a projectile against the CPU |
| 12 | [War Zone Online 0.6](https://yygarchive.org/#game=66338) | Hosted a local practice map, walked, looked around and fired two bursts. Network play is unavailable. |
| 13 | [Gray and Green](https://yygarchive.org/#game=59700) | Started a new game, completed the tutorial, collected both bottles and used Ctrl to enter level one |
| 14 | [Karoshi 2.0](https://yygarchive.org/#game=32253) | Selected stage zero, jumped both ledges, cleared it and restarted the following stage with R |
| 15 | [Super Mario Bros: Kingdom Troubles](https://yygarchive.org/#game=7215) | Advanced the story, navigated the map, entered world one and jumped past the first enemy |
| 16 | [Modern Warfare 2D](https://yygarchive.org/#game=118706) | Started campaign, jumped the gap, picked up a gun, fired, cleared the tutorial and moved in Team Player |
| 17 | [Sonic FGX](https://yygarchive.org/#game=30975) | Waited past the old title timeout, started Main Game, selected Emerald Forest and ran and jumped under player control |
| 18 | [Super Mario: Kamek the Magikoopa...](https://yygarchive.org/#game=2689) | Started Mushroom Hills, ran and jumped across the first gap, collected coins and checked the score |
| 19 | [Crash Bandicoot PC](https://yygarchive.org/#game=2056) | Started Test Level, jumped to the next platform, spun through the crate and collected five fruit with four lives remaining |
| 21 | [Caveman Craig](https://yygarchive.org/#game=33621) | Recruited all three workers, walked to a berry bush, harvested, returned to the cave and trained a preparer |
| 22 | [Syobon Action 3 (Cat Mario 3)](https://yygarchive.org/#game=188416) | Started Stage 1, ran, jumped over the first enemy and reached the first group of blocks |
| 23 | [Crimelife](https://yygarchive.org/#game=15689) | Started a new game, walked into the car park, turned, opened the city map and returned to the same area |
| 24 | [Super Smash Battle 3D](https://yygarchive.org/#game=24709) | Selected Battle Mode, changed fighter, loaded Battle Highway, moved, jumped and triggered a spin attack |
| 25 | [V9+ - Naruto: Ninja Way](https://yygarchive.org/#game=1733) | Started a one-player duel on Grasslands, verified a kunai projectile, moved and continued the fight against the CPU |
| 26 | [Bridging the Gap](https://yygarchive.org/#game=6097) | Built a three-member bridge for $300, ran the train across it, completed level 1 and returned to the level list |
| 27 | [Hover Tank 3D](https://yygarchive.org/#game=22) | Entered the 3D tutorial, drove forward, aimed, fired a shell, turned and returned to the main menu |
| 28 | [Planet Earth Crusaders](https://yygarchive.org/#game=66263) | Changed the team size, started Valley of Strife, spawned a footsoldier, advanced and fired the rifle |
| 29 | [Sonic Colors](https://yygarchive.org/#game=141749) | Handled Continue with no save, selected New Game, advanced the dialogue and ran through rings in Tropical Resort Act 1 |
| 30 | [Karoshi Factory](https://yygarchive.org/#game=50136) | Cleared the first level with both workers, switched control on level 2 and verified restart |
| 31 | [Infinite War](https://yygarchive.org/#game=80741) | Entered Training, walked, ran, picked up the pistol and fired a round at the range |
| 32 | [Silver The Hedgehog Worlds Colli...](https://yygarchive.org/#game=47118) | Started a new game, entered Crystal Falls, jumped past the first obstacles and scored from rings |
| 33 | [Cat Mario 4 (Syobon Action 4)](https://yygarchive.org/#game=215775) | Started the first stage, jumped past the first enemy and advanced beyond the spike row |
| 34 | [Secret Agent Dorito](https://yygarchive.org/#game=7679) | Advanced the briefing, entered the snow mission, climbed the first steps and reached the double-jump sign |
| 35 | [Zombies](https://yygarchive.org/#game=114558) | Passed the first launch prompt, selected Classic, moved the soldier and fired the starting pistol in level 1 |
| 36 | [Super Mario Galaxy PC](https://yygarchive.org/#game=39422) | Started a new game, jumped and ran to the castle, then advanced the dialogue into the opening scene |
| 37 | [Iji](https://yygarchive.org/#game=118428) | Selected Normal, advanced both cutscenes, entered Sector 1, jumped, fired the shotgun, read a logbook and kicked a crate apart |
| 38 | [madnessMADNESSmadness](https://yygarchive.org/#game=102116) | Entered a name, ran and jumped ahead of the wall, scored on defeat, returned to the menu and restarted |
| 39 | [Shotgun FunFun Online](https://yygarchive.org/#game=156833) | Selected a lobby, readied up, joined the built-in offline bots, moved, jumped and fired the shotgun |
| 41 | [Assassin Blue](https://yygarchive.org/#game=44391) | Advanced the opening dialogue and ran and jumped onto two tutorial platforms |
| 42 | [Ancient Ants Adventure](https://yygarchive.org/#game=34591) | Selected the first desert stage, moved the squad, aimed and fired at an enemy |
| 43 | [DoodleBob and the Magic Pencil](https://yygarchive.org/#game=135056) | Advanced the intro, chose the Krusty Krab, jumped over a barrel and fired the pencil |
| 44 | [Lab 14](https://yygarchive.org/#game=30381) | Finished rooms I and II, found the invisible floor after falling and reached room III |
| 45 | [Earth vs Mars](https://yygarchive.org/#game=65679) | Built a collector and deployed Seekers against Mars |
| 46 | [Sonic Generations Fan Game - SAG...](https://yygarchive.org/#game=183083) | Started a new game, entered Green Hill from the hub, ran, jumped and collected rings |
| 47 | [Karoshi](https://yygarchive.org/#game=27431) | Chose level 0, jumped over the walls, reached the spikes and advanced to the next puzzle |
| 48 | [Soldexus](https://yygarchive.org/#game=8865) | Selected file 1, advanced the intro, jumped at the Front Gate and entered the Great Hall |
| 49 | [ZOMGMAN 2](https://yygarchive.org/#game=49917) | Chose Normal story mode, changed the outfit, entered Chapter 1, jumped and punched in the bar |
| 50 | [Super Mario Bros: Bowser's Terror](https://yygarchive.org/#game=362) | Entered World 1, jumped over the first enemy and landed on the hill with the camera following |
| 51 | [Dragonball Z 2008 Burst Limit](https://yygarchive.org/#game=48145) | Selected Arcade and flew across the first fight towards Vegeta |
| 52 | [Mario Bros 3 Engine 6.1 Beta](https://yygarchive.org/#game=1605) | Navigated the World 1 map, entered the first level and ran across the starting area |
| 53 | [Yoshi Keyboard](https://yygarchive.org/#game=3127) | Started level 1-1 and typed letter prompts while running (letters vary) |
| 54 | [Mega Block Man](https://yygarchive.org/#game=58662) | Respawned in Grassland 1, moved and jumped onto the raised path |
| 55 | [Super Slime Soccer 4](https://yygarchive.org/#game=69862) | Played a quick match, moved across the pitch and jumped for the ball |
| 56 | [Terrablox](https://yygarchive.org/#game=157057) | Created a single-player Creative world, walked and mined a block (performance varies) |
| 57 | [Mubbly Tower](https://yygarchive.org/#game=34470) | Stacked three blocks past the target line and started a wave with approximate box collisions |
| 58 | [ByteAlity Tower Defense](https://yygarchive.org/#game=49892) | Created a local profile, loaded the Introduction campaign map and defended the first wave with two towers |
| 59 | [Super Mario Kart Racers 1.032](https://yygarchive.org/#game=25391) | Selected a Grand Prix driver, completed the countdown and drove past the start line on lap one |
| 60 | [Planetoid 2](https://yygarchive.org/#game=61331) | Started a Hominid colony, closed the guide and opened the construction controls |
| 61 | [Super Smash Battle 2](https://yygarchive.org/#game=143619) | Selected Battle Tower, entered round one, moved and attacked a CPU opponent |
| 62 | [Dubloon](https://yygarchive.org/#game=83854) | Created a pirate, dismissed the captain’s log prompt and walked through the doorway into the hold |
| 63 | [10800 zombies](https://yygarchive.org/#game=58194) | Chose a character and jumped up from the bottom passage in the first zombie encounter |
| 64 | [Skydiver Mach II](https://yygarchive.org/#game=16966) | Steered the parachute down and right and scored during the dive |
| 65 | [Return to Sector 9](https://yygarchive.org/#game=7672) | Flew and fired into the first enemy wave with tracker seeking unavailable |
| 66 | [Garden Gnome Carnage](https://yygarchive.org/#game=18644) | Swung the gnome by moving the building, called an airstrike and reached level two |
| 67 | [Worms! 1.71](https://yygarchive.org/#game=2247) | Started an offline skirmish on Slums, walked in both directions and jumped with WASD |
| 68 | [escape from lavender town](https://yygarchive.org/#game=171483) | Passed the intro and walked south into the town with all host integrations isolated |
| 69 | [Spongebob's Jellyfish Adventure](https://yygarchive.org/#game=7158) | Timed the crossing under the jellyfish, reached Patrick and advanced to the second maze |
| 70 | [Ponyvania](https://yygarchive.org/#game=207053) | Completed setup, walked through the forest tutorial and swung the sword |
| 71 | [Frozzd](https://yygarchive.org/#game=20523) | Landed, walked around the first icy planet and jumped from its surface |
| 72 | [seiklus](https://yygarchive.org/#game=2118) | Started file one, watched the opening and ran and jumped across the grass towards the tall plants |
| 73 | [Sonic Heroes 2 Demo #1](https://yygarchive.org/#game=28159) | Ran and jumped through the opening rings on Ride Road |
| 74 | [They Need To Be Fed](https://yygarchive.org/#game=121810) | Jumped between platforms, fed the monster and advanced to tutorial stage 0-2 |
| 75 | [Super Mario Bros: Dark Days](https://yygarchive.org/#game=367) | Entered the first stage, jumped and picked up coins while firing |
| 76 | [Custom Gun](https://yygarchive.org/#game=641) | Used the component menu, selected an option and placed a part on the canvas |
| 77 | [The Sandbox of God](https://yygarchive.org/#game=39) | Started a new world in a disposable profile and triggered a rain event |
| 78 | [Gauntlet Revisited](https://yygarchive.org/#game=51922) | Chose Warrior, started level one and moved through the first passage |
| 79 | [Another Day in the Life of Bob](https://yygarchive.org/#game=72697) | Chose a fresh slot, closed the welcome screen and walked Bob across town |
| 80 | [Swerve](https://yygarchive.org/#game=15027) | Drove and steered in Free Play with traffic (some road and terrain triangles clip) |
| 81 | [ScreenSaver2](https://yygarchive.org/#game=8213) | Aimed and fired at incoming enemies on a virtual wallpaper with desktop capture disabled |
| 82 | [New Super Mario Kart](https://yygarchive.org/#game=43676) | Selected the Mushroom Cup, accelerated past the starting line and steered into the bend |
| 83 | [Stick Battles 2](https://yygarchive.org/#game=76039) | Started a battle against the computer and deployed a unit that marched away from the base |
| 84 | [Sonic Unleashed Unlimited Demo 2.0](https://yygarchive.org/#game=63198) | Entered Tutorial, ran to the first obstacle and jumped onto the raised platform |
| 85 | [Wubly](https://yygarchive.org/#game=2988) | Timed a jump at the first ring in Story Mode and cleared the obstacle |
| 86 | [Dragonball Z 2009 Budokai](https://yygarchive.org/#game=71326) | Chose opponents, entered the Plains arena and used movement and attack controls |
| 87 | [Guns and Spurs](https://yygarchive.org/#game=126583) | Started a new game, ran towards the horse and jumped during the tutorial |
| 88 | [Seven Minutes](https://yygarchive.org/#game=26339) | Moved and jumped onto the orb, triggering the encounter with the floating face |
| 89 | [The Tank Game](https://yygarchive.org/#game=6777) | Drove a tank and fired at targets in a battle with AI tanks |
| 90 | [Naruto- Fire vs Sound Beta](https://yygarchive.org/#game=69455) | Assigned both fighters, started a Grasslands battle, moved and threw a kunai |
| 91 | [Metroid: Confrontation](https://yygarchive.org/#game=55685) | Selected Normal, explored the pause map, jumped over a ledge and fired in the cavern |
| 92 | [Sonic Advanced v4](https://yygarchive.org/#game=25200) | Started Zone 1 Act 1, jumped and ran downhill (bright magenta gaps in the backdrop) |
| 93 | [Ice Arena 3d](https://yygarchive.org/#game=20640) | Started a deathmatch against bots, moved across the snow and used the mouse attack |
| 94 | [Naruto Ultimate Weapon](https://yygarchive.org/#game=38801) | Entered Survival Mode, moved during combat and watched the score rise |
| 95 | [DBZ 2009 Tenkaichi](https://yygarchive.org/#game=69569) | Selected Arcade, moved across the arena and tried attack inputs against the CPU |
| 96 | [Super Mario Bros: Mushroom Journey](https://yygarchive.org/#game=333) | Entered World 1, jumped over the first enemies and scored 200 from two coins |
| 97 | [Challengo](https://yygarchive.org/#game=929) | Picked up the blue key, unlocked the blue door and collected the white key |
| 98 | [Kirby Invaders from the Dark](https://yygarchive.org/#game=124634) | Started Marsh Meadows, flew to the first door, entered the stage and jumped over the first enemy |
| 100 | [BAALVEER](https://yygarchive.org/#game=211732) | Clicked Play, flew up and right past the tutorial markers and took damage from a hazard |

## Startup checks

A rendered start means the WebGPU backend submitted at least one frame without reporting a fatal error during the 1.25 second sample after startup. A startup prompt, loading screen or blank frame can pass. This check does not establish correct gameplay, input, audio, visual accuracy or completion. A recovered project can still fail to start. The preview column covers the static room renderer, independent of later gameplay captures.

Some legacy sound calls use browser audio instead of their original DLLs. Tracker modules and pattern-triggered events may be silent or missing. Games that require native physics, networking or desktop capture can still fail. The test never loads a DLL.

The rank 20 archive, Little fighter 5 turbo, contains `LF4t.exe` and a Little Fighter data directory. The reader found no supported Game Maker game there. Coaster Rider uses an approximate physics implementation. War Zone Online was tested in offline practice only. Hover Tank 3D's network mode is untested. Iji can warn that its settings file is corrupt on a fresh profile. Testing followed Continue without saving. Mubbly Tower uses simplified box physics. ScreenSaver2 uses a generated wallpaper in place of a desktop screenshot. Swerve can clip through terrain and Sonic Advanced v4 has visible gaps in the background. The browser approximates classic display effects and sound frequencies.

0 rendered starts reported errors in compiled scripts. The count is for scripts loaded by the VM. Event code can also fail later when an event first runs.

| Rank | Archive entry | Source | Room preview | Script errors | Result |
| ---: | --- | --- | :---: | ---: | --- |
| 1 | [Crimelife 2](https://yygarchive.org/#game=14296) | 7.0 | Yes | 0 | Rendered |
| 2 | [Mario Kart 64](https://yygarchive.org/#game=2200) | 7.0 | Yes | 0 | Rendered |
| 3 | [Death Worm](https://yygarchive.org/#game=72097) | 6.0 | Yes | 0 | Rendered |
| 4 | [Mario Builder V11-4](https://yygarchive.org/#game=39115) | 8.1 | Yes | 0 | Rendered |
| 5 | [Smash Bros Rumble V0_7](https://yygarchive.org/#game=43778) | 7.0 | Yes | 0 | Rendered with prompt |
| 6 | [Crimelife III](https://yygarchive.org/#game=49250) | 8.0 | Yes | 0 | Rendered |
| 7 | [Warrior Cats- Untold Tales](https://yygarchive.org/#game=163818) | 6.0 | Yes | 0 | Rendered |
| 8 | [Shotgun FunFun](https://yygarchive.org/#game=63494) | 7.0 | Yes | 0 | Rendered |
| 9 | [Sonic Zone](https://yygarchive.org/#game=2699) | 4.20 | Yes | 0 | Rendered |
| 10 | [Coaster Rider](https://yygarchive.org/#game=2745) | 6.0 | Yes | 0 | Rendered |
| 11 | [Naruto-The Shinobi Wars V6 ADV](https://yygarchive.org/#game=7108) | 7.0 | Yes | 0 | Rendered with prompt |
| 12 | [War Zone Online 0.6](https://yygarchive.org/#game=66338) | 7.0 | Yes | 0 | Rendered |
| 13 | [Gray and Green](https://yygarchive.org/#game=59700) | 7.0 | Yes | 0 | Rendered |
| 14 | [Karoshi 2.0](https://yygarchive.org/#game=32253) | 7.0 | Yes | 0 | Rendered |
| 15 | [Super Mario Bros: Kingdom Troubles](https://yygarchive.org/#game=7215) | 6.0 | Yes | 0 | Rendered |
| 16 | [Modern Warfare 2D](https://yygarchive.org/#game=118706) | 8.0 | Yes | 0 | Rendered |
| 17 | [Sonic FGX](https://yygarchive.org/#game=30975) | 7.0 | Yes | 0 | Rendered |
| 18 | [Super Mario: Kamek the Magikoopa...](https://yygarchive.org/#game=2689) | 5.0 | Yes | 0 | Rendered |
| 19 | [Crash Bandicoot PC](https://yygarchive.org/#game=2056) | 7.0 | Yes | 0 | Rendered |
| 20 | [Little fighter 5 turbo](https://yygarchive.org/#game=50616) | Unknown | — | — | Unsupported or unreadable file |
| 21 | [Caveman Craig](https://yygarchive.org/#game=33621) | 7.0 | Yes | 0 | Rendered |
| 22 | [Syobon Action 3 (Cat Mario 3)](https://yygarchive.org/#game=188416) | 8.0 | Yes | 0 | Rendered |
| 23 | [Crimelife](https://yygarchive.org/#game=15689) | 6.0 | Yes | 0 | Rendered |
| 24 | [Super Smash Battle 3D](https://yygarchive.org/#game=24709) | 6.0 | Yes | 0 | Rendered |
| 25 | [V9+ - Naruto: Ninja Way](https://yygarchive.org/#game=1733) | 7.0 | Yes | 0 | Rendered |
| 26 | [Bridging the Gap](https://yygarchive.org/#game=6097) | 6.0 | Yes | 0 | Rendered |
| 27 | [Hover Tank 3D](https://yygarchive.org/#game=22) | 6.0 | Yes | 0 | Rendered |
| 28 | [Planet Earth Crusaders](https://yygarchive.org/#game=66263) | 7.0 | Yes | 0 | Rendered |
| 29 | [Sonic Colors](https://yygarchive.org/#game=141749) | 8.0 | Yes | 0 | Rendered |
| 30 | [Karoshi Factory](https://yygarchive.org/#game=50136) | 7.0 | Yes | 0 | Rendered |
| 31 | [Infinite War](https://yygarchive.org/#game=80741) | 6.0 | Yes | 0 | Rendered |
| 32 | [Silver The Hedgehog Worlds Colli...](https://yygarchive.org/#game=47118) | 6.0 | Yes | 0 | Rendered |
| 33 | [Cat Mario 4 (Syobon Action 4)](https://yygarchive.org/#game=215775) | 8.1 | Yes | 0 | Rendered |
| 34 | [Secret Agent Dorito](https://yygarchive.org/#game=7679) | 7.0 | Yes | 0 | Rendered |
| 35 | [Zombies](https://yygarchive.org/#game=114558) | 8.0 | Yes | 0 | Rendered |
| 36 | [Super Mario Galaxy PC](https://yygarchive.org/#game=39422) | 7.0 | Yes | 0 | Rendered |
| 37 | [Iji](https://yygarchive.org/#game=118428) | 5.3 | Yes | 0 | Rendered |
| 38 | [madnessMADNESSmadness](https://yygarchive.org/#game=102116) | 7.0 | Yes | 0 | Rendered |
| 39 | [Shotgun FunFun Online](https://yygarchive.org/#game=156833) | 8.1 | Yes | 0 | Rendered |
| 40 | [A D R E N A L I N E](https://yygarchive.org/#game=109205) | 6.0 | — | 0 | Rendered with prompt |
| 41 | [Assassin Blue](https://yygarchive.org/#game=44391) | 7.0 | Yes | 0 | Rendered |
| 42 | [Ancient Ants Adventure](https://yygarchive.org/#game=34591) | 7.0 | Yes | 0 | Rendered |
| 43 | [DoodleBob and the Magic Pencil](https://yygarchive.org/#game=135056) | 7.0 | Yes | 0 | Rendered |
| 44 | [Lab 14](https://yygarchive.org/#game=30381) | 6.0 | Yes | 0 | Rendered |
| 45 | [Earth vs Mars](https://yygarchive.org/#game=65679) | 6.0 | Yes | 0 | Rendered |
| 46 | [Sonic Generations Fan Game - SAG...](https://yygarchive.org/#game=183083) | 8.0 | Yes | 0 | Rendered with prompt |
| 47 | [Karoshi](https://yygarchive.org/#game=27431) | 7.0 | Yes | 0 | Rendered |
| 48 | [Soldexus](https://yygarchive.org/#game=8865) | 6.0 | Yes | 0 | Rendered |
| 49 | [ZOMGMAN 2](https://yygarchive.org/#game=49917) | 7.0 | Yes | 0 | Rendered |
| 50 | [Super Mario Bros: Bowser's Terror](https://yygarchive.org/#game=362) | 6.0 | Yes | 0 | Rendered |
| 51 | [Dragonball Z 2008 Burst Limit](https://yygarchive.org/#game=48145) | 7.0 | Yes | 0 | Rendered |
| 52 | [Mario Bros 3 Engine 6.1 Beta](https://yygarchive.org/#game=1605) | 6.0 | Yes | 0 | Rendered |
| 53 | [Yoshi Keyboard](https://yygarchive.org/#game=3127) | 7.0 | Yes | 0 | Rendered |
| 54 | [Mega Block Man](https://yygarchive.org/#game=58662) | 7.0 | Yes | 0 | Rendered |
| 55 | [Super Slime Soccer 4](https://yygarchive.org/#game=69862) | 7.0 | Yes | 0 | Rendered |
| 56 | [Terrablox](https://yygarchive.org/#game=157057) | 8.1 | — | 0 | Rendered |
| 57 | [Mubbly Tower](https://yygarchive.org/#game=34470) | 7.0 | Yes | 0 | Rendered |
| 58 | [ByteAlity Tower Defense](https://yygarchive.org/#game=49892) | 6.0 | — | 0 | Rendered |
| 59 | [Super Mario Kart Racers 1.032](https://yygarchive.org/#game=25391) | 7.0 | Yes | 0 | Rendered |
| 60 | [Planetoid 2](https://yygarchive.org/#game=61331) | 7.0 | Yes | 0 | Rendered |
| 61 | [Super Smash Battle 2](https://yygarchive.org/#game=143619) | 8.0 | Yes | 0 | Rendered |
| 62 | [Dubloon](https://yygarchive.org/#game=83854) | 8.0 | Yes | 0 | Rendered |
| 63 | [10800 zombies](https://yygarchive.org/#game=58194) | 6.0 | Yes | 0 | Rendered |
| 64 | [Skydiver Mach II](https://yygarchive.org/#game=16966) | 7.0 | Yes | 0 | Rendered |
| 65 | [Return to Sector 9](https://yygarchive.org/#game=7672) | 7.0 | Yes | 0 | Rendered |
| 66 | [Garden Gnome Carnage](https://yygarchive.org/#game=18644) | 6.0 | Yes | 0 | Rendered |
| 67 | [Worms! 1.71](https://yygarchive.org/#game=2247) | 6.0 | Yes | 0 | Rendered |
| 68 | [escape from lavender town](https://yygarchive.org/#game=171483) | 8.0 | Yes | 0 | Rendered |
| 69 | [Spongebob's Jellyfish Adventure](https://yygarchive.org/#game=7158) | 7.0 | Yes | 0 | Rendered |
| 70 | [Ponyvania](https://yygarchive.org/#game=207053) | 8.1 | Yes | 0 | Rendered |
| 71 | [Frozzd](https://yygarchive.org/#game=20523) | 7.0 | Yes | 0 | Rendered |
| 72 | [seiklus](https://yygarchive.org/#game=2118) | 5.3 | Yes | 0 | Rendered |
| 73 | [Sonic Heroes 2 Demo #1](https://yygarchive.org/#game=28159) | 7.0 | Yes | 0 | Rendered |
| 74 | [They Need To Be Fed](https://yygarchive.org/#game=121810) | 8.0 | Yes | 0 | Rendered |
| 75 | [Super Mario Bros: Dark Days](https://yygarchive.org/#game=367) | 6.0 | Yes | 0 | Rendered |
| 76 | [Custom Gun](https://yygarchive.org/#game=641) | 7.0 | Yes | 0 | Rendered with prompt |
| 77 | [The Sandbox of God](https://yygarchive.org/#game=39) | 5.3 | Yes | 0 | Rendered |
| 78 | [Gauntlet Revisited](https://yygarchive.org/#game=51922) | 8.1 | — | 0 | Rendered |
| 79 | [Another Day in the Life of Bob](https://yygarchive.org/#game=72697) | 6.0 | Yes | 0 | Rendered |
| 80 | [Swerve](https://yygarchive.org/#game=15027) | 7.0 | Yes | 0 | Rendered |
| 81 | [ScreenSaver2](https://yygarchive.org/#game=8213) | 6.0 | Yes | 0 | Rendered |
| 82 | [New Super Mario Kart](https://yygarchive.org/#game=43676) | 8.0 | Yes | 0 | Rendered |
| 83 | [Stick Battles 2](https://yygarchive.org/#game=76039) | 7.0 | Yes | 0 | Rendered |
| 84 | [Sonic Unleashed Unlimited Demo 2.0](https://yygarchive.org/#game=63198) | 7.0 | Yes | 0 | Rendered |
| 85 | [Wubly](https://yygarchive.org/#game=2988) | 6.0 | Yes | 0 | Rendered |
| 86 | [Dragonball Z 2009 Budokai](https://yygarchive.org/#game=71326) | 7.0 | Yes | 0 | Rendered |
| 87 | [Guns and Spurs](https://yygarchive.org/#game=126583) | 8.0 | Yes | 0 | Rendered |
| 88 | [Seven Minutes](https://yygarchive.org/#game=26339) | 7.0 | Yes | 0 | Rendered |
| 89 | [The Tank Game](https://yygarchive.org/#game=6777) | 7.0 | Yes | 0 | Rendered |
| 90 | [Naruto- Fire vs Sound Beta](https://yygarchive.org/#game=69455) | 7.0 | Yes | 0 | Rendered |
| 91 | [Metroid: Confrontation](https://yygarchive.org/#game=55685) | 7.0 | Yes | 0 | Rendered |
| 92 | [Sonic Advanced v4](https://yygarchive.org/#game=25200) | 7.0 | Yes | 0 | Rendered |
| 93 | [Ice Arena 3d](https://yygarchive.org/#game=20640) | 6.0 | — | 0 | Rendered |
| 94 | [Naruto Ultimate Weapon](https://yygarchive.org/#game=38801) | 7.0 | Yes | 0 | Rendered |
| 95 | [DBZ 2009 Tenkaichi](https://yygarchive.org/#game=69569) | 7.0 | Yes | 0 | Rendered |
| 96 | [Super Mario Bros: Mushroom Journey](https://yygarchive.org/#game=333) | 7.0 | Yes | 0 | Rendered |
| 97 | [Challengo](https://yygarchive.org/#game=929) | 7.0 | Yes | 0 | Rendered |
| 98 | [Kirby Invaders from the Dark](https://yygarchive.org/#game=124634) | 7.0 | Yes | 0 | Rendered |
| 99 | [Pokemon Twilight](https://yygarchive.org/#game=150270) | 8.1 | Yes | 0 | Rendered with prompt |
| 100 | [BAALVEER](https://yygarchive.org/#game=211732) | 8.0 | Yes | 0 | Rendered |

## Longer startup checks

These separate runs count submitted WebGPU frames after launch. The prompt checks also press Continue on in-game messages. A menu can keep drawing frames without any gameplay. The table above uses the same short test across all 100 titles. Bulk import excludes titles that fail a follow-up check. Online shuffle includes every catalogue entry, regardless of these results.

At rank 40, A D R E N A L I N E displays a message that its Windows HTTP library failed to initialise. Continue exits the game before it offers single-player mode. Pokemon Twilight at rank 99 exits after reporting missing Windows networking libraries. Shotgun FunFun Online at rank 39 uses a simulated lobby with built-in computer players, which worked offline.

| Rank | Archive entry | Sample | Continue presses | Frames | Result |
| ---: | --- | ---: | ---: | ---: | --- |
| 1 | [Crimelife 2](https://yygarchive.org/#game=14296) | 10 s | — | 303 | Rendered |
| 2 | [Mario Kart 64](https://yygarchive.org/#game=2200) | 6 s | — | 182 | Rendered |
| 3 | [Death Worm](https://yygarchive.org/#game=72097) | 10 s | — | 302 | Rendered |
| 4 | [Mario Builder V11-4](https://yygarchive.org/#game=39115) | 10 s | — | 440 | Rendered |
| 5 | [Smash Bros Rumble V0_7](https://yygarchive.org/#game=43778) | 6 s | 1 | 229 | Rendered |
| 6 | [Crimelife III](https://yygarchive.org/#game=49250) | 10 s | — | 428 | Rendered |
| 7 | [Warrior Cats- Untold Tales](https://yygarchive.org/#game=163818) | 10 s | — | 304 | Rendered |
| 8 | [Shotgun FunFun](https://yygarchive.org/#game=63494) | 10 s | — | 303 | Rendered |
| 11 | [Naruto-The Shinobi Wars V6 ADV](https://yygarchive.org/#game=7108) | 6 s | 3 | 173 | Rendered |
| 40 | [A D R E N A L I N E](https://yygarchive.org/#game=109205) | 6.5 s | 1 | 1 | Exited during check |
| 46 | [Sonic Generations Fan Game - SAG...](https://yygarchive.org/#game=183083) | 6 s | 1 | 378 | Rendered |
| 54 | [Mega Block Man](https://yygarchive.org/#game=58662) | 6 s | 0 | 198 | Rendered |
| 76 | [Custom Gun](https://yygarchive.org/#game=641) | 6 s | 1 | 188 | Rendered |
| 99 | [Pokemon Twilight](https://yygarchive.org/#game=150270) | 6 s | 2 | 1 | Exited during check |
