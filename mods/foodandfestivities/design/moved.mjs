// Blocks of older versions. They stay known, so that a world keeps them until `moved.rs` puts
// the new ones in their place.
/** Stations that became part of another one. */
export const moved={oven:'stove',hotplate:'stove'};

const opens={type:'boolean'};
const lid={states:{alternate:opens},start:{alternate:'false'}};
/** Storage that is now in Furniture & Decor, with the states that it had here. */
export const stored=[
  {id:'ice_box',en:'Ice Box',pl:'Lodówka',states:{alternate:opens,half:{type:'enum',values:['lower','upper']}},start:{alternate:'false',half:'lower'}},
  {id:'bread_box',en:'Bread Box',pl:'Chlebak',...lid},
  {id:'storage_jars',en:'Storage Jars',pl:'Słoje',...lid},
  {id:'spice_rack',en:'Spice Rack',pl:'Półka z przyprawami',...lid},
  {id:'herb_rack',en:'Herb Rack',pl:'Wieszak na zioła'},
  {id:'vegetable_crate',en:'Vegetable Crate',pl:'Skrzynka na warzywa'},
];
