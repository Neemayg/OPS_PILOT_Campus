"""Create Incident Decisions Table (Slice D)

Revision ID: 0004_slice_d
Revises: 0003_slice_c
Create Date: 2026-09-26 13:00:00.000000

"""
from typing import Sequence, Union
from alembic import op
import sqlalchemy as sa

revision: str = '0004_slice_d'
down_revision: Union[str, None] = '0003_slice_c'
branch_labels: Union[str, Sequence[str], None] = None
depends_on: Union[str, Sequence[str], None] = None


def upgrade() -> None:
    op.create_table(
        'incident_decisions',
        sa.Column('id', sa.String(length=64), nullable=False),
        sa.Column('incident_id', sa.String(length=32), nullable=False),
        sa.Column('context_id', sa.String(length=64), nullable=False),
        sa.Column('model_provider', sa.String(length=64), nullable=False),
        sa.Column('model_version', sa.String(length=64), nullable=False),
        sa.Column('preset_version', sa.String(length=32), nullable=False),
        sa.Column('recommended_priority', sa.String(length=32), nullable=False),
        sa.Column('recommended_routing', sa.String(length=64), nullable=False),
        sa.Column('requires_approval', sa.Boolean(), nullable=False),
        sa.Column('escalation_level', sa.String(length=64), nullable=False),
        sa.Column('confidence', sa.Float(), nullable=False),
        sa.Column('reasoning', sa.Text(), nullable=False),
        sa.Column('structured_payload', sa.JSON(), nullable=False),
        sa.Column('created_at', sa.DateTime(timezone=True), nullable=False),
        sa.ForeignKeyConstraint(['context_id'], ['incident_contexts.id'], ondelete='CASCADE'),
        sa.ForeignKeyConstraint(['incident_id'], ['incidents.id'], ondelete='CASCADE'),
        sa.PrimaryKeyConstraint('id')
    )
    op.create_index(op.f('ix_incident_decisions_context_id'), 'incident_decisions', ['context_id'], unique=False)
    op.create_index(op.f('ix_incident_decisions_incident_id'), 'incident_decisions', ['incident_id'], unique=False)
    op.create_index(op.f('ix_incident_decisions_recommended_priority'), 'incident_decisions', ['recommended_priority'], unique=False)
    op.create_index(op.f('ix_incident_decisions_recommended_routing'), 'incident_decisions', ['recommended_routing'], unique=False)


def downgrade() -> None:
    op.drop_index(op.f('ix_incident_decisions_recommended_routing'), table_name='incident_decisions')
    op.drop_index(op.f('ix_incident_decisions_recommended_priority'), table_name='incident_decisions')
    op.drop_index(op.f('ix_incident_decisions_incident_id'), table_name='incident_decisions')
    op.drop_index(op.f('ix_incident_decisions_context_id'), table_name='incident_decisions')
    op.drop_table('incident_decisions')
