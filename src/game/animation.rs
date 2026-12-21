use crate::{engine::math::{vec3::Vec3}, game::GameSession};

pub fn pivot_animation(session: &mut GameSession){
    let speedx = session.scn.objects[session.pivot.id].physic_object.speed.x;
    let speedz = session.scn.objects[session.pivot.id].physic_object.speed.z;
    if speedx > 0.1{
        session.last_move_direction = crate::game::Direction::Right;
    }else if speedx < -0.1{
        session.last_move_direction = crate::game::Direction::Left;
    }
    if speedx.abs().max(speedz.abs()) > 0.5 {
        for i in 0..session.idle_anim_indices.len(){
            session.scn.objects[session.idle_anim_indices[i]].physic_object.solid = false;
            session.scn.objects[session.idle_anim_indices[i]].physic_object.pos = session.scn.objects[session.pivot.id].physic_object.pos;
            session.scn.objects[session.idle_anim_indices[i]].physic_object.rot = Vec3{x: 1.5708, y: match session.last_move_direction {
                crate::game::Direction::Right => 0.0,
                crate::game::Direction::Left => 3.14159,
                _ => 0.0,
            }, z: 0.0}.to_quat();
            session.scn.objects[session.idle_anim_indices[i]].draw = false;
            session.scn.objects[session.idle_anim_indices[i]].exec(&mut session.eng);
        }
        for i in 0..session.walking_anim_indices.len(){
            session.scn.objects[session.walking_anim_indices[i]].physic_object.solid = false;
            session.scn.objects[session.walking_anim_indices[i]].physic_object.pos = session.scn.objects[session.pivot.id].physic_object.pos;
            session.scn.objects[session.walking_anim_indices[i]].physic_object.rot = Vec3{x: 1.5708, y: match session.last_move_direction {
                crate::game::Direction::Right => 0.0,
                crate::game::Direction::Left => 3.14159,
                _ => 0.0,
            }, z: 0.0}.to_quat();
            if i == session.current_anim_frame{
                //session.pivot.anim_index = session.idle_anim_indices[i];
                session.scn.objects[session.walking_anim_indices[i]].draw = true;
                session.scn.objects[session.walking_anim_indices[i]].exec(&mut session.eng);
            }else{
                session.scn.objects[session.walking_anim_indices[i]].draw = false;
                session.scn.objects[session.walking_anim_indices[i]].exec(&mut session.eng);
            }
        }
    }else{
        for i in 0..session.idle_anim_indices.len(){
            session.scn.objects[session.idle_anim_indices[i]].physic_object.solid = false;
            session.scn.objects[session.idle_anim_indices[i]].physic_object.pos = session.scn.objects[session.pivot.id].physic_object.pos;
            session.scn.objects[session.idle_anim_indices[i]].physic_object.rot = Vec3{x: 1.5708, y: match session.last_move_direction {
                crate::game::Direction::Right => 0.0,
                crate::game::Direction::Left => 3.14159,
                _ => 0.0,
            }, z: 0.0}.to_quat();
            if i == session.current_anim_frame{
                //session.pivot.anim_index = session.idle_anim_indices[i];
                session.scn.objects[session.idle_anim_indices[i]].draw = true;
                session.scn.objects[session.idle_anim_indices[i]].exec(&mut session.eng);
            }else{
                session.scn.objects[session.idle_anim_indices[i]].draw = false;
                session.scn.objects[session.idle_anim_indices[i]].exec(&mut session.eng);
            }
        }
        for i in 0..session.walking_anim_indices.len(){
            session.scn.objects[session.walking_anim_indices[i]].physic_object.solid = false;
            session.scn.objects[session.walking_anim_indices[i]].physic_object.pos = session.scn.objects[session.pivot.id].physic_object.pos;
            session.scn.objects[session.walking_anim_indices[i]].physic_object.rot = Vec3{x: 1.5708, y: match session.last_move_direction {
                crate::game::Direction::Right => 0.0,
                crate::game::Direction::Left => 3.14159,
                _ => 0.0,
            }, z: 0.0}.to_quat();
            session.scn.objects[session.walking_anim_indices[i]].draw = false;
            session.scn.objects[session.walking_anim_indices[i]].exec(&mut session.eng);
        }
    }

    for en in &session.enemies{
        let speedx = session.scn.objects[en.id].physic_object.speed.x;
        let speedz = session.scn.objects[en.id].physic_object.speed.z;
        if speedx.abs().max(speedz.abs()) > 0.5 {
            session.scn.objects[en.id].draw_shadow = false;
            session.scn.objects[en.id].draw = false;
            session.scn.objects[en.id].exec(&mut session.eng);
            for j in 0..session.weframes.len(){
                let iarr = &session.weframes[j];
                for irr in 0..iarr.len(){
                    let i = &iarr[irr];
                    if irr == en.animind{
                        session.scn.objects[*i].physic_object.solid = false;
                        session.scn.objects[*i].physic_object.pos = session.scn.objects[en.id].physic_object.pos;
                        session.scn.objects[*i].mesh.ubo[53] = 1.0;
                        //session.scn.objects[*i].physic_object.rot = Vec3{x: 1.5708, y: 0.0, z: 0.0}.to_quat();
                        if j == session.current_anim_frame{
                            //session.pivot.anim_index = session.idle_anim_indices[i];
                            session.scn.objects[*i].draw = true;
                            session.scn.objects[*i].draw_shadow = true;
                            session.scn.objects[*i].exec(&mut session.eng);
                        }else{
                            session.scn.objects[*i].draw = false;
                            session.scn.objects[*i].draw_shadow = false;
                            session.scn.objects[*i].exec(&mut session.eng);
                        }
                    }
                }
            }
        }else{
            session.scn.objects[en.id].draw_shadow = true;
            session.scn.objects[en.id].draw = true;
            session.scn.objects[en.id].exec(&mut session.eng);
            for j in 0..session.weframes.len(){
                let iarr = &session.weframes[j];
                for i in iarr{
                    session.scn.objects[*i].draw = false;
                    session.scn.objects[*i].draw_shadow = false;
                    session.scn.objects[*i].exec(&mut session.eng);
                }
            }
        }
    }
}

pub fn anim_work(session: &mut GameSession){
    pivot_animation(session);
    session.anim_counter += 1;
    if session.anim_counter >= (session.eng.cpu_fps / 3) as usize {
        session.anim_counter = 0;
        session.current_anim_frame += 1;
        if session.current_anim_frame == 6 {
            session.current_anim_frame = 0;
        }
    }
}