use core::convert::Infallible;

use usf_app::{App, IntoSystemConfigs, Update};
use usf_ecs::prelude::*;
use usf_ecs::substrate::prelude::{Component, Query, Res, ResMut, WorldMut};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Vec3(f64, f64, f64);

impl Vec3 {
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0, self.1 + rhs.1, self.2 + rhs.2)
    }

    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0, self.1 - rhs.1, self.2 - rhs.2)
    }

    fn scale(self, factor: f64) -> Self {
        Self(self.0 * factor, self.1 * factor, self.2 * factor)
    }

    fn length_squared(self) -> f64 {
        self.0 * self.0 + self.1 * self.1 + self.2 * self.2
    }

    fn is_finite(self) -> bool {
        self.0.is_finite() && self.1.is_finite() && self.2.is_finite()
    }
}

struct PointMass;
impl PhenomenonKind for PointMass {}

#[derive(Component, Debug, Clone, Copy)]
struct Position(Vec3);

#[derive(Component, Debug, Clone, Copy)]
struct Velocity(Vec3);

#[derive(Component, Debug, Clone, Copy)]
struct SphericalExtent(f64);

#[derive(Component, Debug, Clone, Copy)]
struct AverageDensity(f64);

#[derive(Debug, Clone, Copy)]
struct BodyDefinition {
    id: PhenomenonId,
    position: Vec3,
    velocity: Vec3,
    radius: f64,
    density: f64,
}

impl BodyDefinition {
    fn mass(self) -> f64 {
        (4.0 / 3.0) * core::f64::consts::PI * self.radius.powi(3) * self.density
    }

    fn contribution(self) -> SphereContribution {
        SphereContribution {
            source: self.id,
            center: self.position,
            radius: self.radius,
            density: self.density,
        }
    }

    fn is_valid(self) -> bool {
        self.position.is_finite()
            && self.velocity.is_finite()
            && self.radius.is_finite()
            && self.radius > 0.0
            && self.density.is_finite()
            && self.density >= 0.0
            && self.mass().is_finite()
    }
}

fn bodies_are_separated(first: BodyDefinition, second: BodyDefinition) -> bool {
    let distance_squared = first.position.sub(second.position).length_squared();
    distance_squared.is_finite() && distance_squared > 0.0
}

#[derive(Debug, Clone, Copy)]
struct SphereContribution {
    source: PhenomenonId,
    center: Vec3,
    radius: f64,
    density: f64,
}

#[derive(Debug, Clone)]
struct MassField(Vec<SphereContribution>);

impl FieldRead for MassField {
    type Address = Vec3;
    type Value = f64;
    type Error = Infallible;

    fn sample(&self, address: &Self::Address) -> Result<Option<Self::Value>, Self::Error> {
        let density = self
            .0
            .iter()
            .filter(|sphere| sphere.center.sub(*address).length_squared() <= sphere.radius.powi(2))
            .map(|sphere| sphere.density)
            .sum();
        Ok(Some(density))
    }
}

#[derive(Debug, Clone)]
struct GravityField(MassField);

impl FieldRead for GravityField {
    type Address = Vec3;
    type Value = Vec3;
    type Error = Infallible;

    fn sample(&self, address: &Self::Address) -> Result<Option<Self::Value>, Self::Error> {
        const G: f64 = 1.0;
        let acceleration = self.0.0.iter().fold(Vec3(0.0, 0.0, 0.0), |sum, sphere| {
            let toward_center = sphere.center.sub(*address);
            let distance_squared = toward_center.length_squared();
            if distance_squared == 0.0 {
                return sum;
            }
            let distance = distance_squared.sqrt();
            let mass = (4.0 / 3.0) * core::f64::consts::PI * sphere.radius.powi(3) * sphere.density;
            let enclosed_fraction = (distance / sphere.radius).min(1.0).powi(3);
            let magnitude = G * mass * enclosed_fraction / distance_squared;
            sum.add(toward_center.scale(magnitude / distance))
        });
        Ok(Some(acceleration))
    }
}

struct GravityInputs<'a> {
    field: &'a GravityField,
    position: Vec3,
}

struct GravityKernel;
impl Kernel<GravityInputs<'_>> for GravityKernel {
    type Output = Vec3;
    type Error = Infallible;

    fn evaluate(&mut self, input: &GravityInputs<'_>) -> Result<Self::Output, Self::Error> {
        Ok(input
            .field
            .sample(&input.position)?
            .unwrap_or(Vec3(0.0, 0.0, 0.0)))
    }
}

#[derive(Debug, Clone, Copy)]
struct OrbitInputs {
    first_position: Vec3,
    first_velocity: Vec3,
    first_mass: f64,
    second_position: Vec3,
    second_velocity: Vec3,
    second_mass: f64,
}

#[derive(Debug, Clone, Copy)]
enum OrbitObservation {
    BoundCandidate { specific_energy: f64 },
    UnboundCandidate { specific_energy: f64 },
}

impl OrbitObservation {
    fn specific_energy(self) -> f64 {
        match self {
            Self::BoundCandidate { specific_energy }
            | Self::UnboundCandidate { specific_energy } => specific_energy,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum AcceptedOrbit {
    Bound { specific_energy: f64 },
    Unbound { specific_energy: f64 },
}

impl AcceptedOrbit {
    fn specific_energy(self) -> f64 {
        match self {
            Self::Bound { specific_energy } | Self::Unbound { specific_energy } => specific_energy,
        }
    }
}

struct AcceptLatestObservation;

impl AcceptLatestObservation {
    fn accept(self, observation: OrbitObservation) -> AcceptedOrbit {
        match observation {
            OrbitObservation::BoundCandidate { specific_energy } => {
                AcceptedOrbit::Bound { specific_energy }
            }
            OrbitObservation::UnboundCandidate { specific_energy } => {
                AcceptedOrbit::Unbound { specific_energy }
            }
        }
    }
}

#[derive(Clone, Default)]
struct OrbitClassifier {
    observations: u64,
}

impl Classifier<OrbitInputs> for OrbitClassifier {
    type Output = OrbitObservation;

    fn classify(&mut self, input: &OrbitInputs) -> Self::Output {
        self.observations += 1;
        let relative_position = input.second_position.sub(input.first_position);
        let relative_velocity = input.second_velocity.sub(input.first_velocity);
        let total_mass = input.first_mass + input.second_mass;
        let specific_energy = 0.5 * relative_velocity.length_squared()
            - total_mass / relative_position.length_squared().sqrt();
        if specific_energy < 0.0 {
            OrbitObservation::BoundCandidate { specific_energy }
        } else {
            OrbitObservation::UnboundCandidate { specific_energy }
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct PairSubject(PhenomenonId, PhenomenonId);

#[derive(Debug, Clone, Copy)]
struct PocState {
    seed: u64,
    ticks: u64,
    phenomenon_ids: [PhenomenonId; 2],
}

struct PocUniverse {
    bodies: [BodyDefinition; 2],
    scale_domains: [u8; 1],
}

#[derive(Debug, Clone, Copy)]
enum PocInstallError {
    DuplicatePhenomenonId,
    InvalidPhenomenon,
    CoincidentPhenomena,
    InvalidClassification,
}

impl From<Infallible> for PocInstallError {
    fn from(never: Infallible) -> Self {
        match never {}
    }
}

impl PocUniverse {
    fn validated_bodies(&self) -> Result<[BodyDefinition; 2], PocInstallError> {
        let mut bodies = self.bodies;
        if bodies[0].id == bodies[1].id {
            return Err(PocInstallError::DuplicatePhenomenonId);
        }
        if bodies.iter().any(|body| !body.is_valid()) {
            return Err(PocInstallError::InvalidPhenomenon);
        }
        if !bodies_are_separated(bodies[0], bodies[1]) {
            return Err(PocInstallError::CoincidentPhenomena);
        }
        bodies.sort_by_key(|body| body.id.get());
        Ok(bodies)
    }
}

impl UniverseComposition for PocUniverse {
    type Scale = u8;
    type InstallError = PocInstallError;

    fn scale_domains(&self) -> &[Self::Scale] {
        &self.scale_domains
    }

    fn install(&self, seed: u64, world: &mut WorldMut<'_>) -> Result<(), Self::InstallError> {
        // Validate the full initial composition before mutating the ECS world.
        let bodies = self.validated_bodies()?;
        let mut classifier = OrbitClassifier::default();
        let observation = classifier.classify(&orbit_inputs(bodies));
        if !observation.specific_energy().is_finite() {
            return Err(PocInstallError::InvalidClassification);
        }
        let accepted_orbit = AcceptLatestObservation.accept(observation);

        let state = PocState {
            seed,
            ticks: 0,
            phenomenon_ids: bodies.map(|body| body.id),
        };
        world.insert_resource(state);
        for body in bodies {
            world.spawn((
                Phenomenon::<PointMass>::new(body.id),
                Position(body.position),
                Velocity(body.velocity),
                SphericalExtent(body.radius),
                AverageDensity(body.density),
            ));
        }

        let mass_field = MassField(bodies.map(BodyDefinition::contribution).to_vec());
        let gravity_field = GravityField(mass_field.clone());
        world.spawn(FieldRepresentation::new(FieldInstance::new(
            FieldId::new("mass"),
            mass_field,
        )));
        world.spawn(FieldRepresentation::new(FieldInstance::new(
            FieldId::new("gravity"),
            gravity_field,
        )));

        println!(
            "Classifier observations retained: {}",
            classifier.observations
        );
        world.insert_resource(classifier);
        println!(
            "Content policy accepted latest orbit observation: {accepted_orbit:?} (specific energy={})",
            accepted_orbit.specific_energy()
        );
        let subject = PairSubject(bodies[0].id, bodies[1].id);
        println!(
            "Accepted classification for pair ({:?}, {:?}): {accepted_orbit:?}",
            subject.0, subject.1
        );
        world.spawn(AcceptedSemanticState::new(SemanticState::new(
            SemanticStateId::new("pair-orbit"),
            subject,
            accepted_orbit,
        )));

        Ok(())
    }
}

fn transition(
    mut bodies: Query<(
        &'static Phenomenon<PointMass>,
        &'static mut Position,
        &'static mut Velocity,
        &'static SphericalExtent,
        &'static AverageDensity,
    )>,
    mut mass_fields: Query<&'static mut FieldRepresentation<MassField>>,
    mut gravity_fields: Query<&'static mut FieldRepresentation<GravityField>>,
    mut accepted_states: Query<&'static mut AcceptedSemanticState<AcceptedOrbit, PairSubject>>,
    mut classifier: ResMut<OrbitClassifier>,
    mut state: ResMut<PocState>,
) {
    const DT: f64 = 0.1;

    let mut current: Vec<_> = bodies
        .iter_mut()
        .map(
            |(phenomenon, position, velocity, extent, density)| BodyDefinition {
                id: phenomenon.id(),
                position: position.0,
                velocity: velocity.0,
                radius: extent.0,
                density: density.0,
            },
        )
        .collect();
    if current.len() != 2 {
        return;
    }
    current.sort_by_key(|body| body.id.get());
    let expected_ids = state.phenomenon_ids;
    if current.iter().any(|body| !body.is_valid())
        || (current[0].id != expected_ids[0] || current[1].id != expected_ids[1])
        || !bodies_are_separated(current[0], current[1])
    {
        return;
    }

    let Ok(mut mass_field) = mass_fields.single_mut() else {
        return;
    };
    let Ok(mut gravity_field) = gravity_fields.single_mut() else {
        return;
    };
    let Ok(mut accepted) = accepted_states.single_mut() else {
        return;
    };
    if mass_field.id().as_str() != "mass"
        || gravity_field.id().as_str() != "gravity"
        || accepted.state().id().as_str() != "pair-orbit"
        || accepted.state().subject().0 != expected_ids[0]
        || accepted.state().subject().1 != expected_ids[1]
    {
        return;
    }

    let mut kernel = GravityKernel;
    let mut proposed = Vec::with_capacity(current.len());
    for body in current {
        let input = GravityInputs {
            field: gravity_field.representation(),
            position: body.position,
        };
        let acceleration = match kernel.evaluate(&input) {
            Ok(value) => value,
            Err(never) => match never {},
        };
        if !acceleration.is_finite() {
            return;
        }
        let velocity = body.velocity.add(acceleration.scale(DT));
        let position = body.position.add(velocity.scale(DT));
        if !position.is_finite() || !velocity.is_finite() {
            return;
        }
        proposed.push(BodyDefinition {
            position,
            velocity,
            ..body
        });
    }
    proposed.sort_by_key(|body| body.id.get());
    let proposed: [BodyDefinition; 2] = match proposed.try_into() {
        Ok(bodies) => bodies,
        Err(_) => return,
    };
    if proposed.iter().any(|body| !body.is_valid())
        || !bodies_are_separated(proposed[0], proposed[1])
    {
        return;
    }

    let mut next_classifier = classifier.clone();
    let observation = next_classifier.classify(&orbit_inputs(proposed));
    if !observation.specific_energy().is_finite() {
        return;
    }
    let accepted_orbit = AcceptLatestObservation.accept(observation);
    let committed_mass = MassField(proposed.map(BodyDefinition::contribution).to_vec());
    let committed_gravity = GravityField(committed_mass.clone());

    for (phenomenon, mut position, mut velocity, _, _) in bodies.iter_mut() {
        if let Some(body) = proposed.iter().find(|body| body.id == phenomenon.id()) {
            position.0 = body.position;
            velocity.0 = body.velocity;
        }
    }
    *mass_field.representation_mut() = committed_mass;
    *gravity_field.representation_mut() = committed_gravity;
    *accepted.state_mut().state_mut() = accepted_orbit;

    state.ticks += 1;
    *classifier = next_classifier;
}

fn orbit_inputs(bodies: [BodyDefinition; 2]) -> OrbitInputs {
    OrbitInputs {
        first_position: bodies[0].position,
        first_velocity: bodies[0].velocity,
        first_mass: bodies[0].mass(),
        second_position: bodies[1].position,
        second_velocity: bodies[1].velocity,
        second_mass: bodies[1].mass(),
    }
}

fn report_bodies(
    bodies: Query<(
        &'static Phenomenon<PointMass>,
        &'static Position,
        &'static Velocity,
        &'static SphericalExtent,
        &'static AverageDensity,
    )>,
    state: Res<PocState>,
    classifier: Res<OrbitClassifier>,
    accepted_states: Query<&'static AcceptedSemanticState<AcceptedOrbit, PairSubject>>,
) {
    println!("Universe seed={}, ticks={}", state.seed, state.ticks);
    println!("Classifier observations={}", classifier.observations);
    if let Ok(accepted) = accepted_states.single() {
        let semantic = accepted.state();
        println!(
            "Semantic State {:?} for ({:?}, {:?}): {:?}",
            semantic.id(),
            semantic.subject().0,
            semantic.subject().1,
            semantic.state()
        );
    }
    for (phenomenon, position, velocity, extent, density) in bodies.iter() {
        println!(
            "Installed Phenomenon {:?}: p={:?}, v={:?}, radius={}, density={}",
            phenomenon.id(),
            position.0,
            velocity.0,
            extent.0,
            density.0
        );
    }
}

fn main() -> Result<(), PocInstallError> {
    let universe = PocUniverse {
        scale_domains: [0],
        bodies: [
            BodyDefinition {
                id: PhenomenonId::new(1),
                position: Vec3(-2.0, 0.0, 0.0),
                velocity: Vec3(0.0, -0.1, 0.0),
                radius: 0.5,
                density: 1.0,
            },
            BodyDefinition {
                id: PhenomenonId::new(2),
                position: Vec3(2.0, 0.0, 0.0),
                velocity: Vec3(0.0, 0.1, 0.0),
                radius: 0.5,
                density: 1.0,
            },
        ],
    };

    let mass_field = MassField(universe.bodies.map(BodyDefinition::contribution).to_vec());
    let gravity_field = GravityField(mass_field.clone());
    let mut gravity_kernel = GravityKernel;
    println!("Scale domains: {:?}", universe.scale_domains());
    println!(
        "Mass density inside Phenomenon 1: {:?}",
        mass_field.sample(&universe.bodies[0].position)?
    );
    let acceleration = gravity_kernel.evaluate(&GravityInputs {
        field: &gravity_field,
        position: Vec3(0.0, 2.0, 0.0),
    })?;
    println!("Gravity field sample at (0, 2, 0): {acceleration:?}");
    println!(
        "Mass procedures refer to phenomena: {:?}",
        mass_field
            .0
            .iter()
            .map(|sphere| sphere.source)
            .collect::<Vec<_>>()
    );

    let mut app = App::new();
    {
        let mut world = app.world_mut();
        universe.install(7, &mut world)?;
        println!("Universe composition installed.");
    }
    app.add_systems(Update, (transition, report_bodies).chain());
    app.update();
    app.update();
    println!("Accepted orbital semantic state installed for the pair.");
    Ok(())
}
