#!/usr/bin/env python3
"""Build the reviewable compatibility inventory from exported vanilla numeric data."""
import argparse, csv, hashlib, io, json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
COLORS = ['white','orange','magenta','light_blue','yellow','lime','pink','gray','light_gray','cyan','purple','blue','brown','green','red','black']
FACING = ['south','west','north','east']

def metadata(b, m):
    bid=b['id']
    if bid in [6,17,18]:
        kind=['oak','spruce','birch','undefined_species'][m&3]
        if bid==6:return f'{kind}; growth_ready={bool(m&8)}; bit2_unused={bool(m&4)}'
        if bid==18:return f'{kind}; persistent={bool(m&4)}; decay_check={bool(m&8)}'
        return kind+('; high bits unused' if m&12 else '')
    if bid in [8,9,10,11]:return f'falling={bool(m&8)}; level={m&7}; '+('source' if m==0 else 'flowing')
    if bid==26:return f'{FACING[m&3]}; occupied={bool(m&4)}; head={bool(m&8)}'
    if bid in [27,28]:return f'rail_shape={m&7}'+('; undefined shape' if m&7>5 else '')+f'; powered={bool(m&8)}'
    if bid in [29,33,34]:return f'face={m&7} (0 down,1 up,2 north,3 south,4 west,5 east; 6/7 undefined); '+('sticky=' if bid==34 else 'extended=')+str(bool(m&8))
    if bid==31:return {0:'shrub',1:'grass',2:'fern'}.get(m,'undefined vegetation variant')
    if bid==35:return COLORS[m]
    if bid in [43,44]:return {0:'stone',1:'sandstone',2:'wood',3:'cobblestone'}.get(m,'undefined slab variant; no upside-down slabs in Beta')
    if bid in [50,75,76]:return 'mount='+{1:'west support',2:'east support',3:'north support',4:'south support',5:'floor'}.get(m,'undefined')
    if bid in [51,55,81,83]:return ('signal_strength=' if bid==55 else 'age=')+str(m)
    if bid in [53,67]:return {0:'ascending east',1:'ascending west',2:'ascending south',3:'ascending north'}.get(m,'undefined stair state')
    if bid in [23,61,62,65,68]:return {2:'north',3:'south',4:'west',5:'east'}.get(m,'undefined facing')
    if bid in [59,60]:return ('growth=' if bid==59 else 'moisture=')+str(m)+(' (outside natural 0..7)' if m>7 else '')
    if bid==63:return f'rotation={m*22.5} degrees'
    if bid in [64,71]:return f'orientation={m&3}; open={bool(m&4)}; upper={bool(m&8)}; Beta repeats facing/open in both halves'
    if bid==66:return ['north-south','east-west','ascending east','ascending west','ascending north','ascending south','south-east curve','south-west curve','north-west curve','north-east curve'][m] if m<10 else 'undefined rail shape'
    if bid in [69,77]:return f'mount={m&7}; active={bool(m&8)}; '+('lever mounts 1..6' if bid==69 else 'button mounts 1..4')
    if bid in [70,72]:return {0:'unpressed',1:'pressed'}.get(m,'outside natural 0..1')
    if bid==78:return f'layers={(m&7)+1}; high bit ignored; physical collision at layers >=4 is half height'
    if bid==84:return {0:'empty',1:'record 13',2:'record cat'}.get(m,'undefined record state')
    if bid in [86,91]:return FACING[m] if m<4 else 'undefined pumpkin facing'
    if bid==92:return f'bites={m}'+(' (outside natural 0..5)' if m>5 else '')
    if bid in [93,94]:return f'{FACING[m&3]}; delay_ticks={2*((m>>2)+1)}'
    if bid==96:return f'hinge={m&3}; open={bool(m&4)}; bit3 unused={bool(m&8)}'
    if bid==46:return f'ignition_flag={bool(m&1)}; remaining bits not naturally used'
    return 'unused metadata (preserved on the wire)'

def generate(reference):
    # Git's Windows checkout conversion must not change reference provenance.
    raw=reference.read_bytes().replace(b'\r\n',b'\n'); data=json.loads(raw)
    catalog={'version':'b1.7.3','protocol':14,'reference_sha256':hashlib.sha256(raw).hexdigest(),
      'statuses':{'missing':'No runtime path','partial':'Some behavior or rendering remains incomplete','implemented':'Runtime path with focused tests; full vanilla parity not established','verified':'The specific data or behavior was checked against the identified Java reference'},
      'provenance':data['provenance'],
      'policy':'Status is per feature. A verified numeric definition does not imply a verified whole block, item, entity or recipe.',
      'reserved_ids':{'blocks':[[97,255]],'items':[[0,0],[97,255],[360,2255],[2258,32767]]},'vanilla':{},'oxide':{'diagnostic_terrain':{'status':'implemented','vanilla_world_generation':False},'title_screen':{'status':'implemented','description':'Vanilla stone-block logo at rest; no drop-in animation or random splash; multiplayer adds username input'}},
      'blocks':[], 'items':[], 'entities':[], 'recipes':[], 'smelting':[]}
    features={
      'registry.definitions':('verified','SHA-1 checked Java runtime export: 96 non-air blocks, 202 actual item slots, 151 crafting recipes, 10 smelting recipes'),
      'registry.metadata':('partial','All 16 raw values per block documented; undefined values are preserved; contextual selection overrides are in shapes.rs'),
      'targeting.blocks':('implemented','4 block survival reach; metadata selection bounds; excludes non-pickable blocks'),
      'targeting.entities':('implemented','3 block reach, nearest unoccluded living entity/boat/minecart/TNT/falling block/painting'),
      'selection_outline':('implemented','Depth-tested selection edges on the selected bounds'),
      'mining.progress':('implemented','20 Hz damage accumulation, tool/target changes, start/cancel/finish, 5 tick delay'),
      'mining.parameters':('verified','Java hardness, tool speed, harvest eligibility, maximum durability; water/air penalties follow Java evaluation order'),
      'mining.cracks':('implemented','10 atlas stages; alpha darkening; cleared on correction and target change'),
      'drops':('implemented','Server owns loot rolls, item entity spawning and pickup; Oxide receives resulting item entities/slots'),
      'durability':('implemented','Server owns wear and breakage; incoming window updates drive HUD and held stack'),
      'placement':('partial','Single/multi-block preflight, support, facing, metadata and player collision; server resolves final state; environment lighting checks remain server-side'),
      'interaction.doors_buttons_levers':('implemented','Vanilla right-click packets; server metadata changes update shapes'),
      'interaction.beds':('partial','Right-click and server sleep notification, wake request; sleeping camera pose remains incomplete'),
      'interaction.containers':('implemented','Vanilla panels and slot coordinates; personal inventory, workbench, furnace, dispenser and chest; server transactions; specialized furnace shift/drag incomplete'),
      'inventory.crafting':('implemented','151 exported shaped/shapeless recipes, offset/mirror/wildcard matching, 2x2 and 3x3 grids, output/consumption and bucket containers committed after acceptance'),
      'inventory.armor':('implemented','Four typed one-item armor slots; vanilla IDs, server confirmation and inventory paper doll'),
      'inventory.drop_key':('verified','2026-11-04 vanilla Java fixture: Q sends digging status 4, server corrects held count by one'),
      'chat':('implemented','Protocol 14 chat input/log, 100 UTF-16 units, wrapping/color, history, scrolling and fading; vanilla echo verified'),
      'menus':('implemented','Title Multiplayer/Quit, async connection/cancel/error, pause resume/disconnect, Options/Video Settings with persistent Smooth Lighting; other actions disabled'),
      'menus.controls.layout':('verified','2026-11-12 local Beta Java GuiControls/GameSettings/GuiButton/GuiScreen and en_US.lang: 70x20 key buttons, separate labels, vanilla order, integer positions, Done and background colours; Rust layout tests; custom flight row retained; input semantics excluded; docs/CONTROLS_AND_OXIDE_SETTINGS.md'),
      'rendering.water':('implemented','Beta still/flow texture animation, metadata corner heights, sorted alpha pass without depth writes; underwater fog/overlay incomplete'),
      'rendering.leaves':('implemented','Fancy cutout visibility, seed-based oak foliage map and original pine/birch tint constants'),
      'rendering.lighting':('implemented','Server sky/block light, Beta brightness curves, flat/smooth corner shading, day/night/rain subtraction and local relighting; special-renderer/entity/fog exceptions remain partial'),
      'rendering.biome_colors':('implemented','Java RNG and climate simplex octaves, original grass/foliage colour maps, pine/birch constants, tall-grass coordinate perturbation; requires matching seed/assets'),
      'rendering.lighting.numeric_trace':('verified','Original SHA-1 checked client bytecode: 32 brightness levels, 25 climate/sky samples, 1056 daylight/rain samples and 288 face-colour samples; AO tolerance one byte level; see docs/LIGHTING.md'),
      'rendering.held_items':('implemented','Pixel-strip extrusion, Java first-person transforms and flat material selector preventing wrong texture sheet'),
      'rendering.model_uvs':('verified','Original SHA-1 checked ModelRenderer/TexturedQuad: 144 cuboids and 3456 vertex/UV records across rectangular dimensions, mirror, inflation and XYZ rotation; GPU checks from six sides; see docs/MODEL_MAPPING.md'),
      'rendering.block_uvs':('verified','Original RenderBlocks: all six face UV orientations; shared axis-based mapping for world/held/GUI cubes; 36 reference vertices'),
      'animation.mobs':('partial','Signed rotation bytes, three-tick network targets, render interpolation, 75-degree head limit, original sine lookup and corrected walking bones; special-event/aquatic/slime/wing parity incomplete; see docs/ENTITY_RENDERING.md'),
        'animation.mobs.numeric_trace':('verified','Original SHA-1 checked client bytecode: 108 network/body/gait ticks and 280 walking bone poses; 30/60/144 FPS state equivalence'),
        'rendering.entity_lighting_depth':('implemented','One world brightness per living model, flat RenderHelper normals, double-precision camera-origin subtraction and reversed float depth; GPU sheep/player layers verified from 4 to 128 blocks at large coordinates'),
      'integration.inventory_chat':('verified','2026-11-04 vanilla Java: chat echo, window 0 pickup/place, log crafting/consumption, helmet equip and Q hotbar correction'),
      'server.corrections':('implemented','Predicted placement and completed mining reconcile with authoritative terrain; edited meshes take priority over background streaming; inventory consumption follows server updates'),
      'rendering.special_blocks':('implemented','30 original RenderBlocks model types, 5824 metadata/neighbour entries; 645 independent Java scenes verify geometry/UV/culling and uniform-light colour; special AO remains partial; see docs/SPECIAL_RENDERING.md'),
      'rendering.sign_text_cache':('implemented','Persistent chunk-local GPU text, revision/font invalidation, 64-block/frustum/back-face culling, two-chunk update budget; 5184-sign release benchmark 27.177ms to 0.046ms median CPU preparation and zero steady glyph uploads; see docs/SIGN_TEXT_PERFORMANCE.md'),
      'rendering.objects':('implemented','Textured boats, all carts/cargo, signs/server text, 25 paintings and all protocol-14 object-spawn renderers; special animations and simulation remain partial'),
      'rendering.fire_portal_animation':('verified','Original TextureFX bytecode: all 32 portal frames and eight controlled initial flame states match byte for byte; local fire randomness; 20 Hz GPU uploads'),
      'particles':('partial','Hit/break debris plus mounted torch flame/smoke, lit redstone dust, fire smoke and portal particles; fixed 20 Hz probes/physics, 4000 cap and camera-relative alpha rendering; other emitters remain pending'),
      'sounds':('partial','Local Ogg assets, pitch/volume and distance falloff; incomplete positional mixing and server effect coverage'),
      'sounds.flint_and_steel':('verified','Beta Java item use checks for air beside the clicked face and plays fire.ignite at its center, volume 1 and pitch 0.8 to 1.2. Beta multiplayer runs the item-use sound locally after sending the placement packet.'),
      'integration.stone_chest':('verified','2026-11-04: vanilla Beta 1.7.3 Java server round trip verified placement consumption, premature mining, cobblestone, tool wear and chest cursor/slot transactions; supplied server SHA256 033a127e4a25a60b038f15369c89305a3d53752242a1cff11ae964954e79ba4d'),
      'animation.vanilla':('verified','Pristine Java gs.f_ bytecode: 8 ticks / 8.0 = 0.4 seconds'),
      'authentication.online_mode':('missing','Legacy authenticated login not implemented; offline-mode protocol 14 only'),
      'simulation.local_survival':('missing','Diagnostic previews are not local survival worlds'),
      'movement.numeric_trace':('verified','240 original-JAR samples across 12 heading/jump/drag scenarios match six Rust position/velocity components within 1e-9; collision and input state supplied by harness, not a full Java tick comparison'),
      'movement.fluids':('implemented','Water/lava acceleration, buoyancy, drag, water metadata currents/falling pull and dry-bank escape; read-only prediction over server blocks'),
      'movement.special_blocks':('implemented','Ladder limits/climbing/sneak hold, cobweb next-tick slowdown, soul sand contact slowdown and ice slipperiness; focused fixtures'),
      'survival.air':('implemented','20 Hz local eye-submersion/300-tick air and 20-tick bubble cycle, HUD full/popping sprites; server owns drowning damage'),
      'survival.death_respawn':('implemented','Game over/respawn wait UI, one dimension-aware protocol 9 request, server health/spawn confirmation, same-dimension terrain retention and dimension-change reset'),
      'combat.knockback':('implemented','Protocol 28 signed own-player velocity replaces motion, ordered with teleport corrections; packet and session fixtures'),
      'combat.melee':('implemented','Nearest unoccluded 3-block entity targeting, five-tick held attacks, server-authoritative damage/armor/durability/immunity'),
      'movement.sneak_sync':('implemented','Both Shift keys and protocol 19 start/stop sneak transitions; repeated state does not resend'),
      'integration.death_respawn':('verified','2026-11-04 isolated original Beta server: server-confirmed death, one protocol 9 request, restored health/spawn and resumed terrain streaming; same-dimension retention separately covered by packet fixtures'),
    }
    catalog['vanilla']={k:{'status':s,'evidence':e} for k,(s,e) in features.items()}
    catalog['blocks'].append({'id':0,'name':'air','definition_status':'verified','targeting_status':'implemented','metadata':[{'value':m,'meaning':'unused'} for m in range(16)]})
    for b in data['blocks']:
        catalog['blocks'].append({'id':b['id'],'name':b['name'],'definition_status':'verified','targeting_status':'implemented','rendering_status':'partial','mining_status':'implemented','placement_status':'partial','authority':'server','metadata':[{'value':m,'meaning':metadata(b,m)} for m in range(16)]})
    for i in data['items']:
        item={**i,'definition_status':'verified','behavior_status':'partial','authority':'server'}
        if i['max_damage']>0:item['damage_values']={'first':0,'last_use':i['max_damage'],'breaks_when_damage_exceeds':i['max_damage']}
        elif i['id'] in [6,17,18]:item['damage_values']={'natural_values':[0,1,2],'meaning':['oak','spruce','birch']}
        elif i['id']==35:item['damage_values']={'natural_values':list(range(16)),'meaning':COLORS}
        elif i['id']==44:item['damage_values']={'natural_values':[0,1,2,3],'meaning':['stone','sandstone','wood','cobblestone']}
        elif i['id']==263:item['damage_values']={'natural_values':[0,1],'meaning':['coal','charcoal']}
        elif i['id']==351:item['damage_values']={'natural_values':list(range(16)),'meaning':['ink_sac','rose_red','cactus_green','cocoa_beans','lapis_lazuli','purple','cyan','light_gray','gray','pink','lime','dandelion_yellow','light_blue','magenta','orange','bone_meal']}
        elif i['id']==358:item['damage_values']={'range':[0,32767],'meaning':'map identifier'}
        else:item['damage_values']={'natural_values':[0],'wire_range':[0,65535],'meaning':'unrecognized damage is preserved'}
        catalog['items'].append(item)
    mobs={48:'Mob (abstract)',49:'Monster (abstract)',50:'Creeper',51:'Skeleton',52:'Spider',53:'Giant',54:'Zombie',55:'Slime',56:'Ghast',57:'PigZombie',90:'Pig',91:'Sheep',92:'Cow',93:'Chicken',94:'Squid',95:'Wolf'}
    objects={1:'Boat',10:'Minecart',11:'StorageMinecart',12:'PoweredMinecart',50:'PrimedTNT',60:'Arrow',61:'Snowball',62:'Egg',63:'Fireball',70:'FallingSand',71:'FallingGravel',90:'FishingFloat'}
    for namespace,entries in [('mob',mobs),('object',objects),('nbt',{1:'Item',9:'Painting',10:'Arrow',11:'Snowball',20:'PrimedTnt',21:'FallingSand',40:'Minecart',41:'Boat',**mobs})]:
        for id,name in entries.items():catalog['entities'].append({'namespace':namespace,'id':id,'name':name,'status':'partial','metadata_base':{'0':{'type':'byte','bits':{'0':'burning','1':'sneaking','2':'riding'}}}})
    for kind,packet in [('Player',20),('Item',21),('Painting',25),('Lightning',71)]:catalog['entities'].append({'namespace':'packet','id':packet,'name':kind,'status':'partial'})
    catalog['entity_metadata']={'Player':{'16':'byte: unused'},'Creeper':{'16':'byte: signed fuse direction (-1/1)','17':'byte: charged flag'},'Slime':{'16':'byte: size (naturally 1,2,4)'},'Ghast':{'16':'byte: attacking flag'},'Pig':{'16':'byte: saddle flag'},'Sheep':{'16':'byte: low nibble color; bit4 sheared'},'Wolf':{'16':'byte: bit0 sitting, bit1 angry, bit2 tamed','17':'string: owner','18':'int: health'},'wire_types':{'0':'byte','1':'short','2':'int','3':'float','4':'UTF-16 string','5':'item stack','6':'3 block ints'},'wire_indices':{'range':[0,31],'terminator':127},'implementation':'Byte entries retained; other wire types consumed but not yet stored.'}
    for k in ['recipes','smelting']:
        catalog[k]=[{**r,'key':f'{k}.{n:03}','definition_status':'verified','behavior_status':'implemented' if k=='recipes' else 'partial','authority':'server'} for n,r in enumerate(data[k])]
    target=ROOT/'data/beta-compatibility.json';target.write_text(json.dumps(catalog,indent=2)+'\n')
    out=io.StringIO();writer=csv.writer(out,lineterminator='\n');writer.writerow(['namespace','key','name','definition_status','behavior_status'])
    for namespace in ['blocks','items','entities','recipes','smelting']:
        for row in catalog[namespace]:writer.writerow([namespace,row.get('key',row.get('id')),row.get('name',''),row.get('definition_status','partial'),row.get('behavior_status',row.get('status','partial'))])
    (ROOT/'data/beta-compatibility.csv').write_text(out.getvalue(),newline='\n')
    print(f'{len(catalog["blocks"])} block entries (including air), {len(catalog["items"])} item entries, {len(catalog["entities"])} namespaced entity entries, {len(catalog["recipes"])} crafting + {len(catalog["smelting"])} smelting recipes')

if __name__=='__main__':
    parser=argparse.ArgumentParser();parser.add_argument('--reference',type=Path,default=ROOT/'data/beta-reference.json');args=parser.parse_args();generate(args.reference)
