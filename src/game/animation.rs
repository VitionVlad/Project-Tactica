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
}

pub fn anim_work(session: &mut GameSession){
    pivot_animation(session);
    session.anim_counter += 1;
    if session.anim_counter >= (session.eng.cpu_fps / 6) as usize {
        session.anim_counter = 0;
        session.current_anim_frame += 1;
        if session.current_anim_frame == 6 {
            session.current_anim_frame = 0;
        }
    }
}