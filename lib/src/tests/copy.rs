use crate::util::{copy_database, generate_uuid_v1};
use crate::{ijson, AllEdgeQuery, Database, Edge, Identifier, PipePropertyQuery, QueryOutputValue, SpecificEdgeQuery, SpecificVertexQuery, Vertex};

pub fn should_copy_empty_database<S: crate::Datastore, D: crate::Datastore>(source: &Database<S>, dest: &Database<D>) -> Result<(), crate::Error> {

    let (vertex_count, edge_count) = copy_database(source, dest)?;
    assert_eq!(vertex_count, 0);
    assert_eq!(edge_count, 0);

    Ok(())
}

pub fn should_copy_vertices_with_ids<S: crate::Datastore, D: crate::Datastore>(source: &Database<S>, dest: &Database<D>) -> Result<(), crate::Error> {

    // Create vertices with specific IDs
    let id1 = generate_uuid_v1();
    let id2 = generate_uuid_v1();
    let vertex1 = Vertex::with_id(id1, Identifier::new("type1")?);
    let vertex2 = Vertex::with_id(id2, Identifier::new("type2")?);

    source.create_vertex(&vertex1)?;
    source.create_vertex(&vertex2)?;

    // Copy the database
    let (vertex_count, edge_count) = copy_database(source, dest)?;
    assert_eq!(vertex_count, 2);
    assert_eq!(edge_count, 0);

    // Verify vertices exist in destination with same IDs
    let result = dest.get(SpecificVertexQuery::new(vec![vertex1.id, vertex2.id]))?;
    if let Some(QueryOutputValue::Vertices(vertices)) = result.into_iter().next() {
        assert_eq!(vertices.len(), 2);
        assert!(vertices.iter().any(|v| v.id == id1));
        assert!(vertices.iter().any(|v| v.id == id2));
    } else {
        panic!("Expected vertices in destination");
    }

    Ok(())
}

pub fn should_copy_edges<S: crate::Datastore, D: crate::Datastore>(source: &Database<S>, dest: &Database<D>) -> Result<(), crate::Error> {

    // Create vertices and edges
    let vertex1 = Vertex::new(Identifier::new("type1")?);
    let vertex2 = Vertex::new(Identifier::new("type2")?);
    let vertex3 = Vertex::new(Identifier::new("type3")?);

    source.create_vertex(&vertex1)?;
    source.create_vertex(&vertex2)?;
    source.create_vertex(&vertex3)?;

    let edge1 = Edge::new(vertex1.id, Identifier::new("edge1")?, vertex2.id);
    let edge2 = Edge::new(vertex2.id, Identifier::new("edge2")?, vertex3.id);

    source.create_edge(&edge1)?;
    source.create_edge(&edge2)?;

    // Copy the database
    let (vertex_count, edge_count) = copy_database(source, dest)?;
    assert_eq!(vertex_count, 3);
    assert_eq!(edge_count, 2);

    // Verify edges exist in destination
    let edges_result = dest.get(AllEdgeQuery)?;
    if let Some(QueryOutputValue::Edges(edges)) = edges_result.into_iter().next() {
        assert_eq!(edges.len(), 2);
        assert!(edges.iter().any(|e| e.outbound_id == vertex1.id && e.inbound_id == vertex2.id));
        assert!(edges.iter().any(|e| e.outbound_id == vertex2.id && e.inbound_id == vertex3.id));
    } else {
        panic!("Expected edges in destination");
    }

    Ok(())
}

pub fn should_copy_properties<S: crate::Datastore, D: crate::Datastore>(source: &Database<S>, dest: &Database<D>) -> Result<(), crate::Error> {

    // Create vertices with properties
    let vertex = Vertex::new(Identifier::new("type1")?);
    source.create_vertex(&vertex)?;

    let prop_name = Identifier::new("name")?;
    let prop_value = ijson!("test_value");
    source.set_properties(SpecificVertexQuery::new(vec![vertex.id]), prop_name, &prop_value)?;

    // Create edge with properties
    let vertex2 = Vertex::new(Identifier::new("type2")?);
    source.create_vertex(&vertex2)?;
    let edge = Edge::new(vertex.id, Identifier::new("edge1")?, vertex2.id);
    source.create_edge(&edge)?;

    let edge_prop_name = Identifier::new("weight")?;
    let edge_prop_value = ijson!(42);
    source.set_properties(SpecificEdgeQuery::new(vec![edge.clone()]), edge_prop_name, &edge_prop_value)?;

    // Copy the database
    let (vertex_count, edge_count) = copy_database(source, dest)?;
    assert_eq!(vertex_count, 2);
    assert_eq!(edge_count, 1);

    // Verify vertex properties
    let vertex_props_query = PipePropertyQuery::new(Box::new(SpecificVertexQuery::new(vec![vertex.id]).into()))?;
    let vertex_props = dest.get(vertex_props_query)?;
    if let Some(QueryOutputValue::VertexProperties(props)) = vertex_props.into_iter().next() {
        assert_eq!(props.len(), 1);
        assert_eq!(props[0].props.len(), 1);
        assert_eq!(props[0].props[0].value, prop_value);
    } else {
        panic!("Expected vertex properties in destination");
    }

    // Verify edge properties
    let edge_props_query = PipePropertyQuery::new(Box::new(SpecificEdgeQuery::new(vec![edge.clone()]).into()))?;
    let edge_props = dest.get(edge_props_query)?;
    if let Some(QueryOutputValue::EdgeProperties(props)) = edge_props.into_iter().next() {
        assert_eq!(props.len(), 1);
        assert_eq!(props[0].props.len(), 1);
        assert_eq!(props[0].props[0].value, edge_prop_value);
    } else {
        panic!("Expected edge properties in destination");
    }

    Ok(())
}

pub fn should_not_overwrite_existing_vertices<S: crate::Datastore, D: crate::Datastore>(source: &Database<S>, dest: &Database<D>) -> Result<(), crate::Error> {

    // Create a vertex with a specific ID in both databases
    let id = generate_uuid_v1();
    let vertex_source = Vertex::with_id(id, Identifier::new("source_type")?);
    let vertex_dest = Vertex::with_id(id, Identifier::new("dest_type")?);

    source.create_vertex(&vertex_source)?;
    dest.create_vertex(&vertex_dest)?;

    // Add a property to the destination vertex to verify it's not overwritten
    let prop_name = Identifier::new("original")?;
    let prop_value = ijson!("dest_value");
    dest.set_properties(SpecificVertexQuery::new(vec![vertex_dest.id]), prop_name, &prop_value)?;

    // Copy should not overwrite the existing vertex
    let (vertex_count, _edge_count) = copy_database(&source, &dest)?;
    assert_eq!(vertex_count, 0); // No new vertices should be created

    // Verify the destination vertex still has its original type and property
    let result = dest.get(SpecificVertexQuery::new(vec![vertex_dest.id]))?;
    if let Some(QueryOutputValue::Vertices(vertices)) = result.into_iter().next() {
        assert_eq!(vertices.len(), 1);
        assert_eq!(vertices[0].t, Identifier::new("dest_type")?);
    } else {
        panic!("Expected vertex in destination");
    }

    // Verify property is still there
    let prop_result_query = PipePropertyQuery::new(Box::new(SpecificVertexQuery::new(vec![vertex_dest.id]).into()))?;
    let prop_result = dest.get(prop_result_query)?;
    if let Some(QueryOutputValue::VertexProperties(props)) = prop_result.into_iter().next() {
        assert_eq!(props.len(), 1);
        assert_eq!(props[0].props[0].value, prop_value);
    } else {
        panic!("Expected property in destination");
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_copy_empty_database() {
        let source = crate::MemoryDatastore::new_db();
        let dest = crate::MemoryDatastore::new_db();
        should_copy_empty_database(&source, &dest).unwrap();
    }

    #[test]
    fn test_copy_vertices_with_ids() {
        let source = crate::MemoryDatastore::new_db();
        let dest = crate::MemoryDatastore::new_db();
        should_copy_vertices_with_ids(&source, &dest).unwrap();
    }

    #[test]
    fn test_copy_edges() {
        let source = crate::MemoryDatastore::new_db();
        let dest = crate::MemoryDatastore::new_db();
        should_copy_edges(&source, &dest).unwrap();
    }

    #[test]
    fn test_copy_properties() {
        let source = crate::MemoryDatastore::new_db();
        let dest = crate::MemoryDatastore::new_db();
        should_copy_properties(&source, &dest).unwrap();
    }

    #[test]
    fn test_not_overwrite_existing() {
        let source = crate::MemoryDatastore::new_db();
        let dest = crate::MemoryDatastore::new_db();
        should_not_overwrite_existing_vertices(&source, &dest).unwrap();
    }
}