use r2r::{self, QosProfile};
use serde_json::json;

const OBSTACLES_AVOID_API_ID: i64 = 1001;

pub struct ObsAvoidClient {
    req_puber: r2r::Publisher<r2r::unitree_api::msg::Request>,
}
// ros2 topic pub -r 10 \
//  --qos-reliability reliable \
// --qos-durability volatile --qos-depth 1 \
// /api/obstacles_avoid/request unitree_api/msg/Request \
//  "{header: {identity: {id: 1001, api_id: 1001}, \
// lease: {id: 0}, policy: {priority: 10, noreply: false}}, \
// parameter: \"{\\\"enable\\\": false}\"}"

impl ObsAvoidClient {
    pub fn from_node(node: &mut r2r::Node) -> Result<Self, r2r::Error> {
        let req_puber = node.create_publisher::<r2r::unitree_api::msg::Request>(
            "/api/obstacles_avoid/request",
            QosProfile::default(),
        )?;
        Ok(Self { req_puber })
    }

    pub fn new(node_name: &str, namespace: &str) -> Result<(Self, r2r::Node), r2r::Error> {
        let ctx = r2r::Context::create()?;
        let mut node = r2r::Node::create(ctx, node_name, namespace)?;
        let client = Self::from_node(&mut node)?;
        Ok((client, node))
    }

    pub fn set_enable(&self, req: &mut r2r::unitree_api::msg::Request, enable: bool) {
        req.header.identity.api_id = OBSTACLES_AVOID_API_ID;
        req.parameter = json!({ "enable": enable }).to_string();
        let _ = self.req_puber.publish(req);
    }
}